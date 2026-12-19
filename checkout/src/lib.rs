//! Касса: продажа билета с оплатой картой (глава 40).
//!
//! Порядок: проверить ключ идемпотентности, занять место, списать деньги.
//! Если оплата не прошла, место освобождается.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::sync::Mutex;
use std::time::Instant;

use tracing::{debug, info, warn};

/// Запрос кассы.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SellRequest {
    /// Ключ идемпотентности: один на покупку.
    pub key: String,
    pub session_id: u32,
    pub seat: u32,
    /// Цена в копейках.
    pub price: i64,
    /// Куда отправить билет.
    pub customer_email: String,
    /// Токен карты от платёжного провайдера.
    pub card_token: String,
}

/// Проданный билет.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub session_id: u32,
    pub seat: u32,
    pub price: i64,
    /// Номер списания у провайдера.
    pub charge_id: String,
}

/// Ошибка платёжного провайдера.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaymentError {
    pub message: String,
}

impl fmt::Display for PaymentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

/// Платёжный провайдер.
pub trait Payments: Send + Sync {
    /// Списывает `amount` копеек, возвращает номер списания.
    fn charge(&self, card_token: &str, amount: i64) -> Result<String, PaymentError>;
}

/// Провайдер для тестов: отклоняет карты, токен которых кончается на `0000`.
#[derive(Debug, Default)]
pub struct FakePayments {
    charges: Mutex<u64>,
}

impl Payments for FakePayments {
    fn charge(&self, card_token: &str, amount: i64) -> Result<String, PaymentError> {
        if card_token.ends_with("0000") {
            // Так отвечают настоящие провайдеры: в тексте ошибки — токен карты.
            return Err(PaymentError {
                message: format!("card {card_token} declined: insufficient funds"),
            });
        }
        let mut n = self.charges.lock().unwrap_or_else(|p| p.into_inner());
        *n += 1;
        Ok(format!("ch_{n:06}_{amount}"))
    }
}

/// Почему билет не продан.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SellError {
    /// Место занято другой покупкой.
    SeatTaken,
    /// Ключ уже использован для другой покупки.
    KeyReused,
    /// Оплата не прошла.
    Declined(PaymentError),
}

impl fmt::Display for SellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SellError::SeatTaken => write!(f, "место занято"),
            SellError::KeyReused => write!(f, "ключ уже использован для другой покупки"),
            SellError::Declined(e) => write!(f, "оплата не прошла: {e}"),
        }
    }
}

impl std::error::Error for SellError {}

#[derive(Default)]
struct State {
    /// Ключ → запрос и билет.
    done: HashMap<String, (SellRequest, Ticket)>,
    taken: HashSet<(u32, u32)>,
}

/// Касса с платёжным провайдером `P`.
pub struct Checkout<P> {
    payments: P,
    state: Mutex<State>,
}

impl<P: Payments> Checkout<P> {
    pub fn new(payments: P) -> Self {
        Self { payments, state: Mutex::new(State::default()) }
    }

    /// Продаёт билет. Повтор с тем же ключом и теми же данными возвращает тот же билет.
    ///
    /// Пишет спан `sell` с сеансом, местом и ключом и считает исходы в метрике
    /// `checkout_sales_total`. Почту и токен карты не пишет никуда: ни в логи,
    /// ни в метки метрик.
    #[tracing::instrument(
        name = "sell",
        skip_all,
        fields(session = request.session_id, seat = request.seat, key = %request.key),
    )]
    pub fn sell(&self, request: &SellRequest) -> Result<Ticket, SellError> {
        let (outcome, result) = self.try_sell(request);
        metrics::counter!("checkout_sales_total", "outcome" => outcome.label()).increment(1);
        result
    }

    fn try_sell(&self, request: &SellRequest) -> (Outcome, Result<Ticket, SellError>) {
        {
            let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
            if let Some((earlier, ticket)) = state.done.get(&request.key) {
                if earlier == request {
                    debug!("повтор запроса, билет уже продан");
                    return (Outcome::Repeat, Ok(ticket.clone()));
                }
                info!("ключ уже использован для другой покупки");
                return (Outcome::KeyReused, Err(SellError::KeyReused));
            }
            if !state.taken.insert((request.session_id, request.seat)) {
                info!("место занято");
                return (Outcome::SeatTaken, Err(SellError::SeatTaken));
            }
        }
        // Оплата идёт без блокировки: провайдер отвечает долго.
        let started = Instant::now();
        let charged = self.payments.charge(&request.card_token, request.price);
        let result = if charged.is_ok() { "ok" } else { "declined" };
        metrics::histogram!("checkout_payment_seconds", "result" => result)
            .record(started.elapsed().as_secs_f64());
        match charged {
            Ok(charge_id) => {
                info!(%charge_id, price = request.price, "продано");
                let ticket = Ticket {
                    session_id: request.session_id,
                    seat: request.seat,
                    price: request.price,
                    charge_id,
                };
                let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
                state.done.insert(request.key.clone(), (request.clone(), ticket.clone()));
                (Outcome::Sold, Ok(ticket))
            }
            Err(e) => {
                // Текст ошибки провайдера не пишем: в нём токен карты.
                warn!("оплата отклонена, место освобождено");
                let mut state = self.state.lock().unwrap_or_else(|p| p.into_inner());
                state.taken.remove(&(request.session_id, request.seat));
                (Outcome::Declined, Err(SellError::Declined(e)))
            }
        }
    }
}

/// Исход продажи для метрики. Меток ровно пять, сколько бы ни было покупок.
#[derive(Debug, Clone, Copy)]
enum Outcome {
    Sold,
    Repeat,
    SeatTaken,
    KeyReused,
    Declined,
}

impl Outcome {
    fn label(self) -> &'static str {
        match self {
            Outcome::Sold => "sold",
            Outcome::Repeat => "repeat",
            Outcome::SeatTaken => "seat_taken",
            Outcome::KeyReused => "key_reused",
            Outcome::Declined => "declined",
        }
    }
}
