//! projector: сеанс от расписания до закрытия продаж по командам кассы.

use projector::{Command, Screening, describe, parse_command};

fn main() {
    let screening = Screening::new("Солярис", 8);
    println!("«{}»: {}", screening.film(), screening.status());
    let mut screening = screening.open_sales();
    println!("«{}»: {}", screening.film(), screening.status());

    let script = ["продать 3", "отчёт", "продать 9", "продать сто", "продать 5", "закрыть"];
    for line in script {
        let Some(command) = parse_command(line) else {
            println!("  {line:<12} → не понял команду");
            continue;
        };
        match command {
            Command::Sell(count) => match screening.sell(count) {
                Ok(left) => println!("  {line:<12} → продано, свободно {left}"),
                Err(e) => {
                    println!("  {line:<12} → нельзя: просят {}, свободно {}", e.asked, e.free)
                }
            },
            Command::Report => println!("  {line:<12} → {}", describe(screening.sold())),
            Command::Close => break,
        }
    }
    let closed = screening.close_sales();
    println!("«{}»: {}, {}", closed.film(), closed.status(), describe(closed.sold()));
}
