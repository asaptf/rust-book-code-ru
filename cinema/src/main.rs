//! cinema: сажает компанию в зал и рисует схему.
//!
//! Использование: `cinema <сколько человек>`.

use std::env;
use std::process;

use cinema::{COLS, Hall, ROWS, seat_group, total_price};

const USAGE: &str = "использование: cinema <сколько человек>";

/// Печатает подсказку и завершает программу. Обратно управление не вернётся,
/// поэтому тип результата — `!`.
fn usage() -> ! {
    eprintln!("{USAGE}");
    process::exit(2);
}

/// Зал к началу сеанса: часть билетов уже продана.
fn sold_so_far() -> Hall {
    let mut hall = [[false; COLS]; ROWS];
    for (row, col) in [(0, 3), (1, 1), (1, 2), (2, 3), (2, 4), (3, 0), (3, 7), (4, 5)] {
        hall[row][col] = true;
    }
    hall
}

/// Схема зала: `x` — продано раньше, `*` — наши места, `.` — свободно.
fn render(before: Hall, after: Hall) -> String {
    let mut out = String::from("   экран\n");
    for row in 0..ROWS {
        out.push_str(&format!("{} ", row + 1));
        for col in 0..COLS {
            let mark = if before[row][col] {
                'x'
            } else if after[row][col] {
                '*'
            } else {
                '.'
            };
            out.push(mark);
        }
        out.push('\n');
    }
    out
}

fn main() {
    let Some(arg) = env::args().nth(1) else { usage() };
    let n: usize = match arg.parse() {
        Ok(n) if n > 0 => n,
        _ => usage(),
    };

    let hall = sold_so_far();
    let Some((after, blocks)) = seat_group(hall, n) else {
        eprintln!("на {n} человек мест не хватит");
        process::exit(1);
    };

    print!("{}", render(hall, after));
    for (row, start, size) in &blocks {
        println!("ряд {}, места {}–{}", row + 1, start + 1, start + size);
    }
    if let Some(total) = total_price(&blocks) {
        println!("итого {} ₽ {:02} коп.", total / 100, total % 100);
    }
}
