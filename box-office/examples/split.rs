//! Две изменяемые ссылки на разные залы одного массива.
//!
//! Запуск: `cargo run -p box-office --example split`.

use box_office::{empty_hall, render, seat_group};

fn main() {
    let mut halls = [empty_hall(2, 4), empty_hall(2, 6)];

    // split_at_mut(1) делит залы на два непересекающихся среза:
    // [0..1) и [1..2). Что они не пересекаются, гарантирует сам метод,
    // и компилятор верит его сигнатуре.
    let (left, right) = halls.split_at_mut(1);
    let small = &mut left[0];
    let big = &mut right[0];

    seat_group(small, 3);
    seat_group(big, 5);

    for (i, hall) in halls.iter().enumerate() {
        print!("зал {}\n{}", i + 1, render(hall));
    }
}
