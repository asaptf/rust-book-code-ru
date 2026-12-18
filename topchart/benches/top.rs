//! `cargo bench -p topchart`. Журналы строятся детерминированно, без генератора
//! случайных чисел из внешнего крейта, чтобы замеры повторялись от запуска к запуску.

fn main() {
    divan::main();
}

/// Журнал из `sales` строк по `films` фильмам. Простой линейный конгруэнтный
/// генератор: нам нужна не случайность, а разнообразие.
fn log(sales: usize, films: usize) -> String {
    let mut state: u64 = 42;
    let mut next = || {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        state >> 33
    };
    let mut out = String::new();
    for i in 0..sales {
        let film = next() as usize % films;
        let price = 200 + next() % 10 * 50;
        out.push_str(&format!("{:02}:{:02};Фильм номер {film};{price}\n", i / 60 % 24, i % 60));
    }
    out
}

/// Обычный день: сто тысяч билетов на двадцать фильмов.
#[divan::bench]
fn day(bencher: divan::Bencher) {
    let log = log(100_000, 20);
    bencher.bench(|| topchart::top_films(divan::black_box(&log), 10));
}

/// Фестиваль: те же сто тысяч билетов на две тысячи фильмов.
#[divan::bench]
fn festival(bencher: divan::Bencher) {
    let log = log(100_000, 2_000);
    bencher.bench(|| topchart::top_films(divan::black_box(&log), 10));
}
