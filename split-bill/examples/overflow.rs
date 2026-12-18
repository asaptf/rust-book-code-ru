//! Переполнение i32: в debug-сборке паника, в release — тихий оборот через ноль.
//!
//! cargo run -p split-bill --example overflow
//! cargo run -p split-bill --example overflow --release

fn main() {
    // Платежи в копейках: 15 и 7 миллионов рублей. Строки — чтобы компилятор
    // не посчитал сумму заранее и не поймал переполнение сам.
    let payments = ["1500000000", "700000000"];

    let mut total: i32 = 0;
    for p in payments {
        let amount: i32 = p.parse().unwrap_or(0);
        total += amount;
    }
    println!("итого: {total} коп.");
}
