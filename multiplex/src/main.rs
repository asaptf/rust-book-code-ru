//! multiplex: продаёт билеты компаниям одну за другой и показывает зал.

use multiplex::{empty_hall, free_seats, render, seat_group};

fn main() {
    let mut hall = empty_hall(5, 8);

    for n in [4, 6, 11, 30, 2] {
        hall = match seat_group(hall, n) {
            Ok((after, blocks)) => {
                println!("{n:>2} чел.: {blocks:?}");
                after
            }
            Err(back) => {
                println!("{n:>2} чел.: мест нет");
                back
            }
        };
    }

    print!("{}", render(&hall));
    println!("свободно: {}", free_seats(&hall));
}
