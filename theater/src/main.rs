//! theater: продаёт несколько мест и печатает отчёт зала.

use theater::{Hall, Money};

fn main() {
    let mut hall = Hall::new("Зал 2", 3, 6, Money::rubles(450));
    for (row, seat) in [(2, 3), (2, 4), (2, 4), (4, 1), (3, 6)] {
        match hall.sell(row, seat) {
            Ok(price) => println!("ряд {row}, место {seat}: {price}"),
            Err(error) => println!("ряд {row}, место {seat}: {error}"),
        }
    }
    println!("{}", hall.summary());
}
