//! revenue: выручка за день, скидки, расписание и ленивость итераторов.

use revenue::{Sale, Showtimes, clock, discount, film_revenue};

fn sale(film: &str, seats: u32, price: u32) -> Sale {
    Sale { film: film.to_string(), seats, price }
}

fn main() {
    let sales = vec![
        sale("Сталкер", 2, 40_000),
        sale("Солярис", 1, 40_000),
        sale("Сталкер", 3, 34_000),
        sale("Зеркало", 4, 20_000),
    ];

    let total: u64 = sales.iter().map(Sale::amount).sum();
    println!("выручка за день: {} ₽", total / 100);
    println!("из них «Сталкер»: {} ₽", film_revenue(&sales, "Сталкер") / 100);

    let student = discount(15);
    println!("студенческий билет: {} ₽", student(40_000) / 100);

    let mut seats_sold = 0;
    sales.iter().for_each(|s| seats_sold += s.seats);
    println!("продано мест: {seats_sold}");

    let times: Vec<String> = Showtimes::new(10 * 60, 22 * 60, 135).map(clock).collect();
    println!("сеансы: {}", times.join(" "));

    println!("\nленивость:");
    let first_evening = Showtimes::new(10 * 60, 22 * 60, 135)
        .inspect(|t| println!("  проверяю {}", clock(*t)))
        .find(|&t| t >= 18 * 60);
    if let Some(t) = first_evening {
        println!("первый вечерний: {}", clock(t));
    }
}
