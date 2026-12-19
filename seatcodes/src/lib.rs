// Пример из README проверяется вместе с тестами: `cargo test` запускает его как doctest.
#![doc = include_str!("../README.md")]

/// Место в зале.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    /// Ряд, заглавная латинская буква.
    pub row: char,
    /// Номер места в ряду, с единицы.
    pub number: u32,
}

/// Почему код места не разобрался.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeatError {
    /// Код не начинается с буквы ряда.
    NoRow(String),
    /// После буквы ряда нет номера места от 1 и выше.
    BadNumber(String),
}

impl std::fmt::Display for SeatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SeatError::NoRow(code) => write!(f, "в коде места «{code}» нет буквы ряда"),
            SeatError::BadNumber(code) => write!(f, "в коде места «{code}» неверный номер"),
        }
    }
}

impl std::error::Error for SeatError {}

/// Разбирает код места вида «A12». Ряд можно писать и строчной буквой: «a12».
pub fn parse(code: &str) -> Result<Seat, SeatError> {
    let mut chars = code.chars();
    let row = chars
        .next()
        .filter(char::is_ascii_alphabetic)
        .ok_or_else(|| SeatError::NoRow(code.to_string()))?
        .to_ascii_uppercase();
    match chars.as_str().parse::<u32>() {
        Ok(number) if number > 0 => Ok(Seat { row, number }),
        _ => Err(SeatError::BadNumber(code.to_string())),
    }
}

/// Разбирает диапазон мест в одном ряду: «A3-A6» — места с 3 по 6 ряда A.
pub fn parse_range(code: &str) -> Option<Vec<Seat>> {
    let (from, to) = code.split_once('-')?;
    let (from, to) = (parse(from).ok()?, parse(to).ok()?);
    if from.row != to.row || from.number > to.number {
        return None;
    }
    Some((from.number..=to.number).map(|number| Seat { row: from.row, number }).collect())
}
