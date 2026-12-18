//! orders: продаёт билеты по файлу заказов и печатает отчёт.
//!
//! `cargo run -p orders` читает `orders/orders.txt`,
//! `cargo run -p orders -- путь` — любой другой файл.

use std::{env, fs};

use anyhow::Context;
use orders::{Hall, Money, process};

fn main() -> anyhow::Result<()> {
    let path = env::args()
        .nth(1)
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/orders.txt").to_string());
    let text = fs::read_to_string(&path)
        .with_context(|| format!("не удалось прочитать заказы из {path}"))?;

    let mut hall = Hall::new(5, 8, Money::rubles(400));
    let report = process(&mut hall, &text);

    for (order, paid) in &report.sold {
        println!("ряд {}, место {}: {:?}, {paid}", order.row + 1, order.seat + 1, order.ticket);
    }
    for error in &report.errors {
        eprintln!("{error}");
    }
    println!(
        "продано {}, ошибок {}, выручка {}",
        report.sold.len(),
        report.errors.len(),
        report.revenue()
    );
    Ok(())
}
