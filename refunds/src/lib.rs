//! Возврат билетов. Сколько вернуть, зависит от того, за сколько минут
//! до начала сеанса покупатель пришёл, и от того, куплен ли билет по акции.
//!
//! ```
//! use refunds::{Ticket, refund};
//!
//! let ticket = Ticket { price: 45_000, promo: false };
//! assert_eq!(refund(&ticket, 2 * 24 * 60), 45_000);
//! ```

/// За сутки до сеанса и раньше возвращаем всё.
pub const FULL_REFUND_MINUTES: i64 = 24 * 60;
/// За три часа и раньше возвращаем половину.
pub const HALF_REFUND_MINUTES: i64 = 3 * 60;

/// Проданный билет. Цена в копейках.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    pub price: u64,
    pub promo: bool,
}

/// Сумма возврата в копейках, округлённая вниз.
///
/// `minutes_before` — сколько минут осталось до начала сеанса; после начала
/// число отрицательное. Билет по акции возвращается не больше чем наполовину.
///
/// ```
/// use refunds::{Ticket, refund};
///
/// let promo = Ticket { price: 30_001, promo: true };
/// assert_eq!(refund(&promo, 3 * 24 * 60), 15_000);
/// assert_eq!(refund(&promo, -5), 0);
/// ```
pub fn refund(ticket: &Ticket, minutes_before: i64) -> u64 {
    let mut percent = percent_for(minutes_before);
    if ticket.promo {
        percent = percent.min(50);
    }
    ticket.price * percent / 100
}

/// Процент возврата по времени до сеанса.
fn percent_for(minutes_before: i64) -> u64 {
    if minutes_before >= FULL_REFUND_MINUTES {
        100
    } else if minutes_before >= HALF_REFUND_MINUTES {
        50
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_changes_exactly_at_the_boundaries() {
        assert_eq!(percent_for(FULL_REFUND_MINUTES), 100);
        assert_eq!(percent_for(FULL_REFUND_MINUTES - 1), 50);
        assert_eq!(percent_for(HALF_REFUND_MINUTES), 50);
        assert_eq!(percent_for(HALF_REFUND_MINUTES - 1), 0);
    }

    #[test]
    fn nothing_after_the_start() {
        assert_eq!(percent_for(0), 0);
        assert_eq!(percent_for(-90), 0);
    }
}
