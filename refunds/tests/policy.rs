//! Правила возврата глазами кассы: только публичный API крейта.

use refunds::{Ticket, refund};

const REGULAR: Ticket = Ticket { price: 45_000, promo: false };
const PROMO: Ticket = Ticket { price: 30_001, promo: true };

#[test]
fn regular_ticket_two_days_before_is_refunded_in_full() {
    assert_eq!(refund(&REGULAR, 2 * 24 * 60), 45_000);
}

#[test]
fn regular_ticket_on_the_day_is_refunded_by_half() {
    assert_eq!(refund(&REGULAR, 5 * 60), 22_500);
}

#[test]
fn promo_ticket_never_gets_more_than_half_rounded_down() {
    assert_eq!(refund(&PROMO, 7 * 24 * 60), 15_000);
    assert_eq!(refund(&PROMO, 5 * 60), 15_000);
}

#[test]
fn last_hour_brings_nothing() {
    assert_eq!(refund(&REGULAR, 59), 0);
}

#[test]
fn boundaries_are_one_day_and_three_hours_in_plain_minutes() {
    assert_eq!(refund(&REGULAR, 1_440), 45_000);
    assert_eq!(refund(&REGULAR, 1_439), 22_500);
    assert_eq!(refund(&REGULAR, 180), 22_500);
    assert_eq!(refund(&REGULAR, 179), 0);
}

#[test]
fn nothing_after_the_start_however_late() {
    for minutes in [0, -1, -180, -2 * 24 * 60] {
        assert_eq!(refund(&REGULAR, minutes), 0, "минут до сеанса: {minutes}");
    }
}
