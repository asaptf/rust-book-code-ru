//! bookings: афиша дня, брони и лист ожидания.

use bookings::{Bookings, Schedule, Seat, Time};

fn main() {
    let mut day = Schedule::default();
    day.add(Time::at(21, 45), "Солярис");
    day.add(Time::at(12, 0), "Зеркало");
    day.add(Time::at(19, 30), "Сталкер");
    day.add(Time::at(16, 15), "Андрей Рублёв");

    let now = Time::at(17, 0);
    println!("после {now}:");
    for (time, title) in day.from(now) {
        println!("  {time} «{title}»");
    }

    let mut hall = Bookings::default();
    let requests = [
        ("Анна", Seat { row: 5, number: 7 }),
        ("Анна", Seat { row: 5, number: 8 }),
        ("Борис", Seat { row: 5, number: 8 }),
        ("Вера", Seat { row: 2, number: 1 }),
    ];
    for (name, seat) in requests {
        if let Err(error) = hall.book(name, seat) {
            println!("{name}: {error}, ставим в лист ожидания");
            hall.wait(name);
        }
    }
    for (name, seat) in hall.cancel("Анна") {
        println!("Анна отказалась, место {seat} получает {name}");
    }
    for (name, count) in hall.report() {
        println!("{name}: мест {count}");
    }
}
