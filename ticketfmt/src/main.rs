//! Читает строки кассы со стандартного ввода и печатает билеты.

use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        match ticketfmt::parse_line(&line) {
            Some(ticket) => println!("{}", ticketfmt::render(&ticket)),
            None => eprintln!("пропущена строка: {line}"),
        }
    }
}
