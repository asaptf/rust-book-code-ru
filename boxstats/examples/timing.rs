//! Замер `summarize` и `summarize_naive` на журнале из 50 000 строк.
//! Запуск: `cargo run -p boxstats --release --example timing [naive|fast] [повторов медленной]`.
//! `timing write <файл>` записывает тот же журнал в файл: на нём сравнивают другие языки.

#[path = "../tests/naive/mod.rs"]
mod naive;

use std::hint::black_box;
use std::time::Instant;

/// 50 000 строк: 30 фильмов, около пятой части строк — повторы ключей.
fn big_log() -> String {
    let mut state = 42u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut out = String::new();
    for i in 0..50_000u64 {
        let key = if next() % 4 == 0 && i > 0 { next() % i } else { i };
        let (film, session, seat, price) =
            (next() % 30, next() % 40, next() % 300, 30_000 + next() % 5 * 5000);
        out.push_str(&format!("Фильм {film};{session};{seat};{price};key-{key}\n"));
    }
    out
}

fn main() {
    let which = std::env::args().nth(1).unwrap_or_else(|| "both".to_string());
    let naive_rounds = std::env::args().nth(2).and_then(|n| n.parse().ok()).unwrap_or(1);
    let log = big_log();
    if which == "write" {
        let path = std::env::args().nth(2).expect("укажите файл");
        std::fs::write(&path, &log).expect("журнал записан");
        return;
    }
    let run = |name: &str, f: fn(&str) -> boxstats::Report, rounds: u32| {
        let started = Instant::now();
        for _ in 0..rounds {
            black_box(f(black_box(&log)));
        }
        println!("{name}: {:.2} мс", started.elapsed().as_secs_f64() * 1e3 / f64::from(rounds));
    };
    if which != "fast" {
        run("summarize_naive", naive::summarize, naive_rounds);
    }
    if which != "naive" {
        run("summarize", boxstats::summarize, 20);
    }
}
