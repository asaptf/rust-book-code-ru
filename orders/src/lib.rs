//! Заказы билетов из текстового файла. Глава 12: ошибки как значения.
//!
//! Строка заказа — «ряд место билет», например `3 5 студент`. Ряды и места
//! в файле считаются с единицы, как на билете; внутри программы — с нуля.

use std::fmt;
use std::num::ParseIntError;

use thiserror::Error;

/// Деньги в копейках, как в главах 10–11.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(u64);

impl Money {
    /// Ноль рублей.
    pub const ZERO: Money = Money(0);

    /// Целое число рублей.
    pub fn rubles(rubles: u32) -> Money {
        Money(u64::from(rubles) * 100)
    }

    /// Сумма двух денег.
    pub fn plus(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }

    /// Цена со скидкой `percent` процентов, копейки вниз.
    pub fn percent_off(self, percent: u8) -> Money {
        let keep = 100 - u64::from(percent.min(100));
        Money(self.0 * keep / 100)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}

/// Вид билета.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ticket {
    /// Полный.
    Adult,
    /// Студенческий, скидка 15%.
    Student,
    /// Детский, скидка 50%.
    Child,
}

impl Ticket {
    /// Скидка в процентах.
    pub fn discount(self) -> u8 {
        match self {
            Ticket::Adult => 0,
            Ticket::Student => 15,
            Ticket::Child => 50,
        }
    }
}

/// Один заказ: ряд и место (с нуля) и вид билета.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Order {
    pub row: usize,
    pub seat: usize,
    pub ticket: Ticket,
}

/// Что может быть не так со строкой заказа.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("ожидалось «ряд место билет», а слов {0}")]
    WordCount(usize),
    #[error("«{text}» — не номер")]
    NotANumber { text: String, source: ParseIntError },
    #[error("ряды и места считаются с 1")]
    Zero,
    #[error("неизвестный билет «{0}»")]
    UnknownTicket(String),
}

/// Почему не удалось продать место.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum SellError {
    #[error("нет места {seat} в ряду {row}")]
    NoSuchSeat { row: usize, seat: usize },
    #[error("место {seat} в ряду {row} уже продано")]
    AlreadySold { row: usize, seat: usize },
}

/// Любая ошибка обработки заказа.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum OrderError {
    #[error(transparent)]
    Parse(#[from] ParseError),
    #[error(transparent)]
    Sell(#[from] SellError),
}

/// Ошибка с номером строки файла.
#[derive(Debug, PartialEq, Eq)]
pub struct LineError {
    pub line: usize,
    pub error: OrderError,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "строка {}: {}", self.line, self.error)
    }
}

/// Разбирает строку заказа.
pub fn parse_order(line: &str) -> Result<Order, ParseError> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let [row, seat, ticket] = words[..] else {
        return Err(ParseError::WordCount(words.len()));
    };
    Ok(Order { row: number(row)?, seat: number(seat)?, ticket: parse_ticket(ticket)? })
}

/// Номер с единицы в индекс с нуля.
fn number(text: &str) -> Result<usize, ParseError> {
    let n: usize =
        text.parse().map_err(|source| ParseError::NotANumber { text: text.to_string(), source })?;
    n.checked_sub(1).ok_or(ParseError::Zero)
}

fn parse_ticket(word: &str) -> Result<Ticket, ParseError> {
    match word {
        "взрослый" => Ok(Ticket::Adult),
        "студент" => Ok(Ticket::Student),
        "детский" => Ok(Ticket::Child),
        other => Err(ParseError::UnknownTicket(other.to_string())),
    }
}

/// Зал с базовой ценой билета.
#[derive(Debug, Clone)]
pub struct Hall {
    seats: Vec<Vec<bool>>,
    base: Money,
}

impl Hall {
    /// Пустой зал на `rows` рядов по `cols` мест.
    pub fn new(rows: usize, cols: usize, base: Money) -> Hall {
        Hall { seats: vec![vec![false; cols]; rows], base }
    }

    /// Продаёт место по заказу и возвращает цену.
    pub fn sell(&mut self, order: Order) -> Result<Money, SellError> {
        let human = (order.row + 1, order.seat + 1);
        let seat = self
            .seats
            .get_mut(order.row)
            .and_then(|row| row.get_mut(order.seat))
            .ok_or(SellError::NoSuchSeat { row: human.0, seat: human.1 })?;
        if *seat {
            return Err(SellError::AlreadySold { row: human.0, seat: human.1 });
        }
        *seat = true;
        Ok(self.base.percent_off(order.ticket.discount()))
    }
}

/// Итог обработки файла: что продано, что нет и сколько выручено.
#[derive(Debug, Default)]
pub struct Report {
    pub sold: Vec<(Order, Money)>,
    pub errors: Vec<LineError>,
}

impl Report {
    /// Выручка по проданным билетам.
    pub fn revenue(&self) -> Money {
        self.sold.iter().fold(Money::ZERO, |total, (_, paid)| total.plus(*paid))
    }
}

/// Обрабатывает все строки. Пустые строки и строки с `#` пропускает.
/// Ошибка в одной строке не останавливает остальные.
pub fn process(hall: &mut Hall, text: &str) -> Report {
    let mut report = Report::default();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        match handle(hall, line) {
            Ok(sale) => report.sold.push(sale),
            Err(error) => report.errors.push(LineError { line: i + 1, error }),
        }
    }
    report
}

fn handle(hall: &mut Hall, line: &str) -> Result<(Order, Money), OrderError> {
    let order = parse_order(line)?;
    let paid = hall.sell(order)?;
    Ok((order, paid))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_good_line() {
        let order = parse_order("3 5 студент").unwrap();
        assert_eq!(order, Order { row: 2, seat: 4, ticket: Ticket::Student });
    }

    #[test]
    fn reports_what_is_wrong() {
        assert_eq!(parse_order("3 5"), Err(ParseError::WordCount(2)));
        assert_eq!(parse_order("0 1 взрослый"), Err(ParseError::Zero));
        assert_eq!(
            parse_order("3 5 пенсионный"),
            Err(ParseError::UnknownTicket("пенсионный".to_string()))
        );
        let err = parse_order("3 х детский").unwrap_err();
        assert_eq!(err.to_string(), "«х» — не номер");
    }

    #[test]
    fn bad_lines_do_not_stop_the_rest() {
        let mut hall = Hall::new(2, 2, Money::rubles(400));
        let report = process(&mut hall, "1 1 взрослый\n1 1 детский\n\n9 9 взрослый\n2 2 детский\n");
        assert_eq!(report.sold.len(), 2);
        assert_eq!(report.revenue(), Money::rubles(600));
        let messages: Vec<String> = report.errors.iter().map(|e| e.to_string()).collect();
        assert_eq!(
            messages,
            ["строка 2: место 1 в ряду 1 уже продано", "строка 4: нет места 9 в ряду 9",]
        );
    }
}
