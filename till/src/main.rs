//! till: смешанный чек — два билета, буфет и купон.

use till::{Coupon, Money, Receipt, Snack, Ticket};

fn main() {
    let mut receipt = Receipt::default();
    receipt
        .add(Ticket { film: "Сталкер".to_string(), price: Money::rubles(400) })
        .add(Ticket { film: "Сталкер".to_string(), price: Money::rubles(340) })
        .add(Snack { name: "попкорн".to_string(), price: Money::rubles(260) })
        .add(Snack { name: "лимонад".to_string(), price: Money::rubles(150) })
        .add(Coupon { code: "КИНО100".to_string(), discount: Money::rubles(100) });
    println!("{}", receipt.render());
}
