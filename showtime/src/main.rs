//! showtime: сеанс, продажа билетов со скидками и выручка.

use showtime::{Hall, Money, Show};

fn main() {
    let Some(mut show) = Show::builder("Сталкер")
        .time("19:30")
        .hall(Hall::new("Зал 2", 5, 8))
        .price(Money::rubles(350))
        .build()
    else {
        eprintln!("сеанс не собран: нужен зал и цена");
        return;
    };
    println!("{}", show.summary());

    for (row, col, percent, who) in
        [(2, 3, 0, "взрослый"), (2, 4, 15, "студент"), (2, 4, 0, "взрослый")]
    {
        match show.sell(row, col, percent) {
            Some(paid) => println!("ряд {}, место {}: {who}, {paid}", row + 1, col + 1),
            None => println!("ряд {}, место {}: занято", row + 1, col + 1),
        }
    }
    println!("свободно {} мест, выручка {}", show.hall().free_seats(), show.revenue());
}
