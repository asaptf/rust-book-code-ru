//! Цены на билеты и буфет кинотеатра.
//!
//! Всё, у чего есть цена, реализует трейт [`Priced`]. Функции чека
//! обобщённые: им всё равно, билет перед ними, попкорн или комбо.

use std::fmt;
use std::iter::Sum;
use std::ops::Add;
use std::str::FromStr;

/// Деньги в копейках.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Money(u64);

impl Money {
    /// Целое число рублей.
    pub fn rubles(rubles: u32) -> Money {
        Money(u64::from(rubles) * 100)
    }

    /// Цена со скидкой `percent` процентов, копейки вниз.
    pub fn percent_off(self, percent: u8) -> Money {
        let keep = 100 - u64::from(percent.min(100));
        Money(self.0 * keep / 100)
    }
}

impl Add for Money {
    type Output = Money;

    fn add(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::default(), Add::add)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}

/// Почему строка не стала ценой.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseMoneyError {
    /// Пустая строка или лишние символы.
    Malformed(String),
    /// Больше двух цифр после запятой.
    TooPrecise(String),
    /// Сумма не помещается в `u64` копеек.
    TooLarge(String),
}

impl fmt::Display for ParseMoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseMoneyError::Malformed(s) => write!(f, "«{s}» — не сумма"),
            ParseMoneyError::TooPrecise(s) => write!(f, "в «{s}» больше двух знаков копеек"),
            ParseMoneyError::TooLarge(s) => write!(f, "«{s}» — слишком большая сумма"),
        }
    }
}

impl std::error::Error for ParseMoneyError {}

impl FromStr for Money {
    type Err = ParseMoneyError;

    /// Читает «350», «350.5», «350,50». Только цифры, без знака.
    fn from_str(text: &str) -> Result<Money, ParseMoneyError> {
        let malformed = || ParseMoneyError::Malformed(text.to_string());
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
        let (whole, frac) = match text.split_once(['.', ',']) {
            Some((whole, frac)) if digits(frac) => (whole, frac),
            Some(_) => return Err(malformed()),
            None => (text, ""),
        };
        if !digits(whole) {
            return Err(malformed());
        }
        if frac.len() > 2 {
            return Err(ParseMoneyError::TooPrecise(text.to_string()));
        }
        let too_large = || ParseMoneyError::TooLarge(text.to_string());
        let rubles: u64 = whole.parse().map_err(|_| too_large())?;
        // «5» после запятой — это 50 копеек, а не 5.
        let kopecks: u64 = format!("{frac:0<2}").parse().map_err(|_| malformed())?;
        rubles
            .checked_mul(100)
            .and_then(|k| k.checked_add(kopecks))
            .map(Money)
            .ok_or_else(too_large)
    }
}

/// Всё, что продаётся на кассе.
pub trait Priced {
    /// Цена одной штуки.
    fn price(&self) -> Money;

    /// Название для чека.
    fn label(&self) -> String;

    /// Строка чека. Реализация по умолчанию; типы могут её переопределить.
    fn line(&self) -> String {
        format!("{:<24}{:>12}", self.label(), self.price().to_string())
    }
}

/// Вид билета при базовой цене 400 ₽.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ticket {
    Adult,
    Student,
    Child,
}

impl Priced for Ticket {
    fn price(&self) -> Money {
        let base = Money::rubles(400);
        match self {
            Ticket::Adult => base,
            Ticket::Student => base.percent_off(15),
            Ticket::Child => base.percent_off(50),
        }
    }

    fn label(&self) -> String {
        let name = match self {
            Ticket::Adult => "взрослый",
            Ticket::Student => "студенческий",
            Ticket::Child => "детский",
        };
        format!("билет {name}")
    }
}

/// Товар из буфета.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snack {
    pub name: String,
    pub price: Money,
}

impl Priced for Snack {
    fn price(&self) -> Money {
        self.price
    }

    fn label(&self) -> String {
        self.name.clone()
    }
}

/// Комбо из двух позиций со скидкой 10%.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Combo<A, B> {
    pub first: A,
    pub second: B,
}

impl<A: Priced, B: Priced> Priced for Combo<A, B> {
    fn price(&self) -> Money {
        (self.first.price() + self.second.price()).percent_off(10)
    }

    fn label(&self) -> String {
        format!("{} + {}", self.first.label(), self.second.label())
    }
}

/// Сумма по всем позициям.
pub fn total<T: Priced>(items: &[T]) -> Money {
    items.iter().map(Priced::price).sum()
}

/// Самая дорогая позиция.
pub fn most_expensive<T>(items: &[T]) -> Option<&T>
where
    T: Priced,
{
    items.iter().max_by_key(|item| item.price())
}

/// Чек: строка на позицию и итог.
pub fn receipt(items: &[impl Priced]) -> String {
    let mut text = String::new();
    for item in items {
        text.push_str(&item.line());
        text.push('\n');
    }
    text.push_str(&format!("{:<24}{:>12}", "итого", total(items).to_string()));
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_parses_without_floats() {
        assert_eq!("19.99".parse(), Ok(Money(1999)));
        assert_eq!("350,5".parse(), Ok(Money(35050)));
        assert_eq!("400".parse(), Ok(Money::rubles(400)));
        assert!(matches!("1.999".parse::<Money>(), Err(ParseMoneyError::TooPrecise(_))));
        for bad in ["", "-1", "1.", ".5", "12a", "1 000"] {
            assert!(matches!(bad.parse::<Money>(), Err(ParseMoneyError::Malformed(_))), "{bad}");
        }
        assert!(matches!("184467440737095517".parse::<Money>(), Err(ParseMoneyError::TooLarge(_))));
    }

    #[test]
    fn generic_functions_work_for_any_priced_type() {
        let tickets = [Ticket::Adult, Ticket::Child, Ticket::Student];
        assert_eq!(total(&tickets), Money::rubles(940));
        assert_eq!(most_expensive(&tickets), Some(&Ticket::Adult));
        let combo = Combo {
            first: Ticket::Student,
            second: Snack { name: "попкорн".to_string(), price: Money::rubles(260) },
        };
        assert_eq!(combo.price(), Money::rubles(540));
        assert_eq!(total::<Snack>(&[]), Money::default());
    }
}
