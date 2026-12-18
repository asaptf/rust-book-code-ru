//! box-office: два зала, продажа билетов и перенос сеанса из закрытого зала.

use box_office::{emptiest, empty_hall, render, seat_group, transfer};

fn main() {
    let mut halls = vec![empty_hall(4, 6), empty_hall(5, 8)];

    for n in [3, 5, 2] {
        if let Some(blocks) = seat_group(&mut halls[0], n) {
            println!("зал 1, {n} чел.: {blocks:?}");
        }
    }
    print!("{}", render(&halls[0]));

    if let Some(hall) = emptiest(&halls) {
        println!("свободнее всего в зале на {} рядов", hall.len());
    }

    println!("зал 1 закрывается, переносим зрителей в зал 2");
    match transfer(&mut halls, 0, 1) {
        Some(blocks) => println!("новые места: {blocks:?}"),
        None => println!("в зале 2 не хватит мест"),
    }
    print!("{}", render(&halls[1]));
}
