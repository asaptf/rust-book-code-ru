//! Метки циклов: тот же поиск мест, что и `find_block`, только «в лоб».
//!
//! Запуск: `cargo run -p cinema --example labels`.

use cinema::{COLS, Hall, ROWS, find_block, row_order};

/// Перебираем все стартовые места и проверяем каждое по `n` мест.
/// Нашли занятое — бросаем этот старт и переходим к следующему.
fn find_with_continue(hall: Hall, n: usize) -> Option<(usize, usize)> {
    if n == 0 || n > COLS {
        return None;
    }
    for row in row_order(ROWS) {
        'start: for start in 0..=COLS - n {
            for taken in hall[row].into_iter().skip(start).take(n) {
                if taken {
                    continue 'start;
                }
            }
            return Some((row, start));
        }
    }
    None
}

/// То же без отдельной функции: блок с меткой — выражение,
/// и `break 'search значение` выходит сразу из всех циклов.
fn main() {
    let mut hall = [[false; COLS]; ROWS];
    hall[2][3] = true;
    let n = 4;

    let found = 'search: {
        if n == 0 || n > COLS {
            break 'search None;
        }
        for row in row_order(ROWS) {
            'start: for start in 0..=COLS - n {
                for taken in hall[row].into_iter().skip(start).take(n) {
                    if taken {
                        continue 'start;
                    }
                }
                break 'search Some((row, start));
            }
        }
        None
    };

    println!("метка у блока:    {found:?}");
    println!("continue 'start:  {:?}", find_with_continue(hall, n));
    println!("find_block:       {:?}", find_block(hall, n));
}
