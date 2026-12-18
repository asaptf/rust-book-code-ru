//! Список мест, который кассир вводит одной строкой: `A1-A4,Б7,Б8`.
//!
//! Элемент списка — место (`Б7`) или диапазон мест одного ряда (`A1-A4`). Ряд — одна
//! заглавная буква, латинская или русская; номер места — от 1 до [`MAX_NUMBER`].
//! Пробелы вокруг элементов допускаются. За один раз можно выбрать не больше
//! [`MAX_SEATS`] мест.

use std::fmt;

/// Наибольший номер места в ряду.
pub const MAX_NUMBER: u16 = 999;

/// Сколько мест можно выбрать за один раз.
pub const MAX_SEATS: usize = 50;

/// Место в зале.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seat {
    pub row: char,
    pub number: u16,
}

impl fmt::Display for Seat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", self.row, self.number)
    }
}

/// Почему список мест не разобран.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecError {
    /// Пустая строка или пустой элемент (`A1,,A2`).
    Empty,
    /// Элемент не похож на место: `{0}` — сам элемент.
    BadSeat(String),
    /// Диапазон через два ряда (`A5-Б2`) или задом наперёд (`A5-A1`).
    BadRange(String),
    /// Мест больше [`MAX_SEATS`].
    TooMany,
}

/// Разбирает список мест.
///
/// ```
/// use seatspec::{Seat, parse};
///
/// let seats = parse("A1-A3, Б7").unwrap();
/// assert_eq!(seats.len(), 4);
/// assert_eq!(seats[3], Seat { row: 'Б', number: 7 });
/// ```
pub fn parse(spec: &str) -> Result<Vec<Seat>, SpecError> {
    let mut seats = Vec::new();
    for item in spec.split(',').map(str::trim) {
        if item.is_empty() {
            return Err(SpecError::Empty);
        }
        let (first, last) = match item.split_once('-') {
            Some((a, b)) => (seat(a.trim())?, seat(b.trim())?),
            None => {
                let s = seat(item)?;
                (s, s)
            }
        };
        if first.row != last.row || first.number > last.number {
            return Err(SpecError::BadRange(item.to_string()));
        }
        // Считаем размер диапазона до того, как его разворачивать: «A1-A999» — это
        // 999 мест, и выделять под них память ради отказа незачем.
        let count = usize::from(last.number - first.number) + 1;
        if seats.len() + count > MAX_SEATS {
            return Err(SpecError::TooMany);
        }
        seats.extend((first.number..=last.number).map(|number| Seat { row: first.row, number }));
    }
    Ok(seats)
}

/// Одно место: заглавная буква ряда и номер.
fn seat(text: &str) -> Result<Seat, SpecError> {
    let bad = || SpecError::BadSeat(text.to_string());
    let mut chars = text.chars();
    let row = chars.next().ok_or_else(bad)?;
    if !is_row(row) {
        return Err(bad());
    }
    let digits = chars.as_str();
    // `u16::from_str` принимает и `+5`; нам нужны только цифры.
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return Err(bad());
    }
    let number: u16 = digits.parse().map_err(|_| bad())?;
    if !(1..=MAX_NUMBER).contains(&number) {
        return Err(bad());
    }
    Ok(Seat { row, number })
}

fn is_row(c: char) -> bool {
    c.is_ascii_uppercase() || ('А'..='Я').contains(&c) || c == 'Ё'
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seats(spec: &str) -> Vec<String> {
        parse(spec).unwrap().iter().map(Seat::to_string).collect()
    }

    #[test]
    fn single_seats_and_ranges() {
        assert_eq!(seats("A1-A3,Б7"), ["A1", "A2", "A3", "Б7"]);
        assert_eq!(seats(" C10 - C11 , Ё1 "), ["C10", "C11", "Ё1"]);
        assert_eq!(seats("A5-A5"), ["A5"]);
    }

    #[test]
    fn bad_input_is_an_error_not_a_panic() {
        assert_eq!(parse(""), Err(SpecError::Empty));
        assert_eq!(parse("A1,,A2"), Err(SpecError::Empty));
        assert_eq!(parse("a1"), Err(SpecError::BadSeat("a1".into())));
        assert_eq!(parse("A0"), Err(SpecError::BadSeat("A0".into())));
        assert_eq!(parse("A+5"), Err(SpecError::BadSeat("A+5".into())));
        assert_eq!(parse("A1000"), Err(SpecError::BadSeat("A1000".into())));
        assert_eq!(parse("A5-A1"), Err(SpecError::BadRange("A5-A1".into())));
        assert_eq!(parse("A1-Б2"), Err(SpecError::BadRange("A1-Б2".into())));
    }

    #[test]
    fn the_limit_counts_seats_not_items() {
        assert_eq!(parse("A1-A50").unwrap().len(), MAX_SEATS);
        assert_eq!(parse("A1-A50,Б1"), Err(SpecError::TooMany));
        assert_eq!(parse("A1-A999"), Err(SpecError::TooMany));
    }
}
