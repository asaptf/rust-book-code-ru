//! Сеанс, который проходит состояния «запланирован → продажи → закрыт»,
//! и разбор команд кассы паттернами.

use std::marker::PhantomData;

/// Состояние сеанса. Только типы этого крейта могут быть состояниями.
pub trait State: sealed::Sealed {
    /// Название состояния для журнала.
    const NAME: &'static str;
}

mod sealed {
    pub trait Sealed {}
}

/// Сеанс запланирован, билеты не продаются.
#[derive(Debug)]
pub enum Scheduled {}
/// Продажи открыты.
#[derive(Debug)]
pub enum Open {}
/// Продажи закрыты, сеанс идёт или прошёл.
#[derive(Debug)]
pub enum Closed {}

impl sealed::Sealed for Scheduled {}
impl sealed::Sealed for Open {}
impl sealed::Sealed for Closed {}

impl State for Scheduled {
    const NAME: &'static str = "запланирован";
}
impl State for Open {
    const NAME: &'static str = "продажи открыты";
}
impl State for Closed {
    const NAME: &'static str = "закрыт";
}

/// Сеанс в состоянии `S`. Состояние есть только в типе, в памяти его нет.
#[derive(Debug)]
pub struct Screening<S: State> {
    film: String,
    seats: u32,
    sold: u32,
    state: PhantomData<S>,
}

impl<S: State> Screening<S> {
    pub fn film(&self) -> &str {
        &self.film
    }

    pub fn sold(&self) -> u32 {
        self.sold
    }

    pub fn status(&self) -> &'static str {
        S::NAME
    }

    fn into_state<T: State>(self) -> Screening<T> {
        Screening { film: self.film, seats: self.seats, sold: self.sold, state: PhantomData }
    }
}

impl Screening<Scheduled> {
    pub fn new(film: &str, seats: u32) -> Screening<Scheduled> {
        Screening { film: film.to_string(), seats, sold: 0, state: PhantomData }
    }

    /// Открывает продажи. Старое значение поглощается.
    pub fn open_sales(self) -> Screening<Open> {
        self.into_state()
    }
}

impl Screening<Open> {
    /// Продаёт `count` билетов, если хватает мест.
    pub fn sell(&mut self, count: u32) -> Result<u32, SellError> {
        let free = self.seats - self.sold;
        if count == 0 || count > free {
            return Err(SellError { asked: count, free });
        }
        self.sold += count;
        Ok(self.seats - self.sold)
    }

    pub fn close_sales(self) -> Screening<Closed> {
        self.into_state()
    }
}

/// Мест не хватает или просят ноль билетов.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SellError {
    pub asked: u32,
    pub free: u32,
}

/// Команда кассы.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Sell(u32),
    Close,
    Report,
}

/// Разбирает строку вида «продать 3», «закрыть», «отчёт».
pub fn parse_command(line: &str) -> Option<Command> {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        ["продать", count] => {
            let Ok(count) = count.parse::<u32>() else {
                return None;
            };
            Some(Command::Sell(count))
        }
        ["закрыть"] => Some(Command::Close),
        ["отчёт" | "отчет"] => Some(Command::Report),
        _ => None,
    }
}

/// Словами: сколько билетов продано.
pub fn describe(sold: u32) -> String {
    let word = match (sold % 10, sold % 100) {
        (_, 11..=14) => "билетов",
        (1, _) => "билет",
        (2..=4, _) => "билета",
        _ => "билетов",
    };
    format!("{sold} {word}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sells_until_full() {
        let mut screening = Screening::new("Сталкер", 5).open_sales();
        assert_eq!(screening.sell(3), Ok(2));
        assert_eq!(screening.sell(3), Err(SellError { asked: 3, free: 2 }));
        let closed = screening.close_sales();
        assert_eq!((closed.sold(), closed.status()), (3, "закрыт"));
        assert_eq!(
            std::mem::size_of::<Screening<Open>>(),
            std::mem::size_of::<Screening<Closed>>()
        );
    }

    #[test]
    fn parses_commands() {
        assert_eq!(parse_command("продать 2"), Some(Command::Sell(2)));
        assert_eq!(parse_command(" отчет "), Some(Command::Report));
        assert_eq!(parse_command("продать два"), None);
        assert_eq!(parse_command("продать 2 3"), None);
        assert_eq!(
            [1, 2, 5, 11, 21, 112].map(describe),
            ["1 билет", "2 билета", "5 билетов", "11 билетов", "21 билет", "112 билетов"]
        );
    }
}
