//! Продажа билетов с хранением в SQLite (глава 39).
//!
//! Касса может повторить запрос: связь оборвалась, ответа не было, и она шлёт
//! то же самое ещё раз с тем же ключом идемпотентности. Второй билет при этом
//! продаваться не должен.

use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions};

/// Билет.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub id: i64,
    pub session_id: i64,
    pub seat: i64,
    pub price: i64,
}

/// Запрос кассы на продажу.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellRequest {
    /// Ключ идемпотентности: касса придумывает его один раз на покупку.
    pub key: String,
    pub session_id: i64,
    pub seat: i64,
    /// Цена в копейках.
    pub price: i64,
}

/// Почему билет не продан.
#[derive(Debug)]
pub enum SellError {
    /// Нет такого сеанса.
    NoSession,
    /// Нет такого места в зале: места нумеруются с 1 до `sessions.seats`.
    NoSeat,
    /// Место уже продано по другому ключу.
    SeatTaken,
    /// Ключ уже использован для другой покупки (другой сеанс, место или цена).
    KeyReused,
    /// Ошибка базы данных.
    Db(sqlx::Error),
}

impl fmt::Display for SellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SellError::NoSession => write!(f, "нет такого сеанса"),
            SellError::NoSeat => write!(f, "нет такого места"),
            SellError::SeatTaken => write!(f, "место уже продано"),
            SellError::KeyReused => write!(f, "ключ уже использован для другой покупки"),
            SellError::Db(e) => write!(f, "ошибка базы данных: {e}"),
        }
    }
}

impl std::error::Error for SellError {}

impl From<sqlx::Error> for SellError {
    fn from(e: sqlx::Error) -> Self {
        SellError::Db(e)
    }
}

/// Открывает базу (создаёт файл, если его нет) и применяет миграции.
pub async fn connect(url: &str, max_connections: u32) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));
    let pool =
        SqlitePoolOptions::new().max_connections(max_connections).connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}

/// Добавляет сеанс и возвращает его номер.
pub async fn add_session(
    pool: &SqlitePool,
    film: &str,
    hall: i64,
    seats: i64,
) -> Result<i64, sqlx::Error> {
    let row: (i64,) =
        sqlx::query_as("INSERT INTO sessions (film, hall, seats) VALUES (?, ?, ?) RETURNING id")
            .bind(film)
            .bind(hall)
            .bind(seats)
            .fetch_one(pool)
            .await?;
    Ok(row.0)
}

/// Проданные билеты сеанса по номеру места.
///
/// Запрос проверяется при компиляции: `query_as!` сверяет столбцы и типы
/// с базой или с кешем запросов в `.sqlx/`.
pub async fn tickets_for(pool: &SqlitePool, session_id: i64) -> Result<Vec<Ticket>, sqlx::Error> {
    sqlx::query_as!(
        Ticket,
        "SELECT id, session_id, seat, price FROM tickets WHERE session_id = ? ORDER BY seat",
        session_id
    )
    .fetch_all(pool)
    .await
}

/// Продаёт билет.
///
/// - Первый запрос с новым ключом продаёт место и возвращает билет.
/// - Повтор с тем же ключом и тем же сеансом, местом и ценой возвращает тот же
///   билет и ничего не продаёт.
/// - Тот же ключ с другими данными — [`SellError::KeyReused`].
/// - Место занято другим ключом — [`SellError::SeatTaken`].
/// - Нет сеанса или места — [`SellError::NoSession`] и [`SellError::NoSeat`].
///
/// Функцию вызывают одновременно из многих задач с общим пулом соединений.
pub async fn sell(pool: &SqlitePool, request: &SellRequest) -> Result<Ticket, SellError> {
    // Одна инструкция: проверка сеанса и места, вставка и обе уникальности
    // выполняются атомарно, без явной транзакции. При конфликте по любому из
    // ограничений UNIQUE строка не вставляется и RETURNING ничего не возвращает.
    let inserted: Option<(i64,)> = sqlx::query_as(
        "INSERT INTO tickets (session_id, seat, price, idempotency_key)
         SELECT id, ?2, ?3, ?4 FROM sessions WHERE id = ?1 AND ?2 BETWEEN 1 AND seats
         ON CONFLICT DO NOTHING
         RETURNING id",
    )
    .bind(request.session_id)
    .bind(request.seat)
    .bind(request.price)
    .bind(&request.key)
    .fetch_optional(pool)
    .await?;
    if let Some((id,)) = inserted {
        return Ok(Ticket {
            id,
            session_id: request.session_id,
            seat: request.seat,
            price: request.price,
        });
    }
    // Не вставили. Причину выясняем по уже зафиксированным данным: строки,
    // из-за которых случился конфликт, к этому моменту видны.
    let existing: Option<(i64, i64, i64, i64)> =
        sqlx::query_as("SELECT id, session_id, seat, price FROM tickets WHERE idempotency_key = ?")
            .bind(&request.key)
            .fetch_optional(pool)
            .await?;
    if let Some((id, session_id, seat, price)) = existing {
        return if (session_id, seat, price) == (request.session_id, request.seat, request.price) {
            Ok(Ticket { id, session_id, seat, price })
        } else {
            Err(SellError::KeyReused)
        };
    }
    let seats: Option<(i64,)> = sqlx::query_as("SELECT seats FROM sessions WHERE id = ?")
        .bind(request.session_id)
        .fetch_optional(pool)
        .await?;
    match seats {
        None => Err(SellError::NoSession),
        Some((seats,)) if !(1..=seats).contains(&request.seat) => Err(SellError::NoSeat),
        Some(_) => Err(SellError::SeatTaken),
    }
}
