//! tickets: продажа билетов разных видов в один ряд.

use tickets::{Money, Row, Seat, Ticket};

fn main() {
    let base = Money::rubles(400);
    let mut row = Row::new(8);

    row.reserve(2, "Иванова");
    let sales = [
        (3, Ticket::Adult),
        (4, Ticket::Student),
        (5, Ticket::Child { age: 4 }),
        (6, Ticket::Child { age: 9 }),
        (2, Ticket::Adult),
        (3, Ticket::Invitation),
    ];
    for (i, ticket) in sales {
        let document = if ticket.needs_document() { ", документ" } else { "" };
        match row.sell(i, ticket, base) {
            Some(paid) => println!("место {}: {}{document}, {paid}", i + 1, ticket.label()),
            None => println!("место {}: уже продано", i + 1),
        }
    }
    println!("{}", row.render());

    if let Some(Seat::Sold { ticket, paid }) = row.seat(4) {
        println!("место 5 продано: {ticket:?} за {paid}");
    }
    let refund = row.cancel(4).unwrap_or(Money::ZERO);
    println!("возврат за место 5: {refund}");
    println!("{}  выручка {}", row.render(), row.revenue());
}
