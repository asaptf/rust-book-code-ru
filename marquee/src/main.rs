//! marquee: табло с сеансами на сегодня и поиск по названию.

use marquee::{board_line, find_titles, first_word};

const WIDTH: usize = 22;

fn main() {
    let shows = [
        ("Сталкер", "10:00"),
        ("Москва слезам не верит", "13:30"),
        ("Apocalypse Now", "17:00"),
        ("Амели с Монмартра", "20:15"),
    ];

    let border = "─".repeat(WIDTH);
    println!("┌{border}┐");
    for (title, time) in shows {
        println!("│{}│", board_line(title, time, WIDTH));
    }
    println!("└{border}┘");

    let titles: Vec<&str> = shows.iter().map(|(title, _)| *title).collect();
    println!("по запросу «мос»: {:?}", find_titles(&titles, "мос"));

    let title = titles[1];
    println!("«{title}»");
    println!("  длина в байтах: {}", title.len());
    println!("  длина в символах: {}", title.chars().count());
    println!("  первое слово: «{}»", first_word(title));
}
