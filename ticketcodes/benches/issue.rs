//! Когда rayon окупается, а когда нет: размер дня и цена одного кода.

use ticketcodes::{Sale, issue, issue_par};

fn main() {
    divan::main();
}

fn day(n: u32) -> Vec<Sale> {
    (0..n).map(|i| Sale { show: i % 7, customer: i }).collect()
}

const ARGS: [(u32, u32); 4] = [(100, 1), (100_000, 1), (100, 1000), (100_000, 1000)];

#[divan::bench(args = ARGS)]
fn sequential(bencher: divan::Bencher, (n, rounds): (u32, u32)) {
    let sales = day(n);
    bencher.bench(|| issue(divan::black_box(&sales), 42, rounds));
}

#[divan::bench(args = ARGS)]
fn rayon(bencher: divan::Bencher, (n, rounds): (u32, u32)) {
    let sales = day(n);
    bencher.bench(|| issue_par(divan::black_box(&sales), 42, rounds));
}
