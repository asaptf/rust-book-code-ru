//! Цены на билеты: базовая цена кинотеатра и скидка по вторникам за флагом.
//!
//! Флаг живёт в той же конфигурации, что и цены. Сервис перечитывает её на ходу,
//! поэтому скидку включают по кинотеатрам и выключают целиком без нового выпуска.

use axum::{
    Json, Router,
    extract::{Query, State},
    http::StatusCode,
    routing::get,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashMap},
    str::FromStr,
};
use tokio::sync::watch;

/// День недели сеанса.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weekday {
    Mon,
    Tue,
    Wed,
    Thu,
    Fri,
    Sat,
    Sun,
}

/// Неизвестное обозначение дня недели.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownDay(pub String);

impl FromStr for Weekday {
    type Err = UnknownDay;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "mon" => Ok(Weekday::Mon),
            "tue" => Ok(Weekday::Tue),
            "wed" => Ok(Weekday::Wed),
            "thu" => Ok(Weekday::Thu),
            "fri" => Ok(Weekday::Fri),
            "sat" => Ok(Weekday::Sat),
            "sun" => Ok(Weekday::Sun),
            other => Err(UnknownDay(other.to_string())),
        }
    }
}

/// Постепенное включение: общий выключатель и список кинотеатров, где фича уже работает.
///
/// Выключатель отдельно от списка, чтобы при аварии выключить всё одним полем и потом
/// включить обратно, не вспоминая, до каких кинотеатров дошли.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rollout {
    /// Общий выключатель. `false` — фича выключена везде.
    pub enabled: bool,
    /// Кинотеатры, где фича включена.
    pub cinemas: BTreeSet<String>,
}

impl Rollout {
    /// Включена ли фича для этого кинотеатра.
    pub fn is_on(&self, cinema: &str) -> bool {
        self.enabled && self.cinemas.contains(cinema)
    }
}

/// Конфигурация цен.
///
/// Неизвестные поля молча пропускаются (без `deny_unknown_fields`): прошлая версия
/// сервиса прочитает конфигурацию новой, и откат не упрётся в файл настроек.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Config {
    /// Кинотеатр → базовая цена в рублях.
    pub cinemas: HashMap<String, u32>,
    /// Скидка 30% по вторникам. Нет в файле — выключена.
    #[serde(default)]
    pub tuesday_discount: Rollout,
}

impl Config {
    /// Разбирает конфигурацию из JSON.
    pub fn parse(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }

    /// Цена билета на сеанс в кинотеатре в этот день. `None` — кинотеатр неизвестен.
    pub fn price(&self, cinema: &str, day: Weekday) -> Option<u32> {
        let base = *self.cinemas.get(cinema)?;
        if day == Weekday::Tue && self.tuesday_discount.is_on(cinema) {
            Some(seventy_percent(base))
        } else {
            Some(base)
        }
    }
}

/// 70% цены, округлённые до рубля, половина — вверх: 455 → 318,5 → 319.
fn seventy_percent(price: u32) -> u32 {
    // 70% от u32 всегда меньше u32::MAX, так что ошибки здесь быть не может.
    u32::try_from((u64::from(price) * 7 + 5) / 10).unwrap_or(price)
}

#[derive(Deserialize)]
struct PriceQuery {
    cinema: String,
    day: String,
}

/// Ответ на запрос цены.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct PriceAnswer {
    /// Кинотеатр.
    pub cinema: String,
    /// День недели.
    pub day: Weekday,
    /// Цена в рублях.
    pub price: u32,
}

/// Маршруты: `/health`, `/price?cinema=…&day=…` и `/flags` — какие флаги сейчас включены.
///
/// Каждый запрос читает последнюю конфигурацию из `watch`-канала; отправитель канала
/// перечитывает файл (см. `main.rs`) или тест.
pub fn app(config: watch::Receiver<Config>) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/price", get(price))
        .route("/flags", get(flags))
        .with_state(config)
}

async fn price(
    State(config): State<watch::Receiver<Config>>,
    Query(q): Query<PriceQuery>,
) -> Result<Json<PriceAnswer>, (StatusCode, String)> {
    let day: Weekday = q
        .day
        .parse()
        .map_err(|UnknownDay(d)| (StatusCode::BAD_REQUEST, format!("неизвестный день «{d}»")))?;
    let price = config
        .borrow()
        .price(&q.cinema, day)
        .ok_or_else(|| (StatusCode::NOT_FOUND, format!("неизвестный кинотеатр «{}»", q.cinema)))?;
    Ok(Json(PriceAnswer { cinema: q.cinema, day, price }))
}

/// Ответ `/flags`: состояние флагов, каким его сейчас видит этот экземпляр сервиса.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Flags {
    /// Скидка по вторникам.
    pub tuesday_discount: Rollout,
}

async fn flags(State(config): State<watch::Receiver<Config>>) -> Json<Flags> {
    Json(Flags { tuesday_discount: config.borrow().tuesday_discount.clone() })
}
