//! Что на самом деле делает `as` с числами, которые не помещаются.
//!
//! cargo run -p split-bill --example casts

fn main() {
    let big: i32 = 300;
    let negative: i32 = -1;
    let huge: f64 = 1e20;
    let price: f64 = 19.99;
    let count: u64 = 5_000_000_000;
    // NaN из строки: явный f64::NAN as i64 clippy поймал бы сам.
    let nan: f64 = "NaN".parse().unwrap_or(0.0);

    println!("300_i32 as u8        = {}", big as u8);
    println!("-1_i32 as u32        = {}", negative as u32);
    println!("1e20_f64 as i64      = {}", huge as i64);
    println!("NaN as i64           = {}", nan as i64);
    println!("5_000_000_000 as u32 = {}", count as u32);
    println!("19.99 * 100.0        = {}", price * 100.0);
    println!("(19.99 * 100.0) as u64 = {}", (price * 100.0) as u64);
    println!();
    println!("u8::try_from(300_i32)  = {:?}", u8::try_from(big));
    println!("u32::try_from(-1_i32)  = {:?}", u32::try_from(negative));
    println!("u64::from(255_u8)      = {}", u64::from(255_u8));
}
