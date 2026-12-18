//! refunds: сколько вернуть за билет в разное время до сеанса.

use refunds::{Ticket, refund};

fn main() {
    let tickets = [
        ("обычный", Ticket { price: 45_000, promo: false }),
        ("по акции", Ticket { price: 30_001, promo: true }),
    ];
    let moments = [
        ("за двое суток", 2 * 24 * 60),
        ("за пять часов", 5 * 60),
        ("за час", 60),
        ("после начала", -10),
    ];
    for (kind, ticket) in &tickets {
        println!("билет {kind}, {}.{:02} ₽:", ticket.price / 100, ticket.price % 100);
        for (label, minutes) in moments {
            let back = refund(ticket, minutes);
            println!("  {label:<14} → {}.{:02} ₽", back / 100, back % 100);
        }
    }
}
