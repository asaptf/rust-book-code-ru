//! Деньги в копейках.

use std::fmt;

/// Сумма в копейках. Поле приватное: создать `Money` можно только через
/// методы, поэтому дробных рублей и отрицательных сумм не бывает.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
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

    /// Сумма, умноженная на число билетов.
    pub fn times(self, count: usize) -> Money {
        let count = u64::try_from(count).unwrap_or(u64::MAX);
        Money(self.0.saturating_mul(count))
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}
