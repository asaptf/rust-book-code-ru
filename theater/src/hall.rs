//! Зал: ряды, продажа мест и выручка.

mod row;

use std::fmt;

use crate::money::Money;
use crate::report;
use row::Row;

/// Почему место не продано.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SellError {
    /// Такого места в зале нет.
    NoSuchSeat { row: usize, seat: usize },
    /// Место уже продано.
    AlreadySold { row: usize, seat: usize },
}

impl fmt::Display for SellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SellError::NoSuchSeat { row, seat } => write!(f, "нет места {seat} в ряду {row}"),
            SellError::AlreadySold { row, seat } => {
                write!(f, "место {seat} в ряду {row} уже продано")
            }
        }
    }
}

impl std::error::Error for SellError {}

/// Зал с одной ценой билета.
///
/// Инвариант: `sold` всегда равно числу занятых мест во всех рядах.
/// Поэтому поля приватные и меняются только через `sell`.
#[derive(Debug, Clone)]
pub struct Hall {
    name: String,
    rows: Vec<Row>,
    price: Money,
    sold: usize,
}

impl Hall {
    /// Пустой зал на `rows` рядов по `seats` мест.
    pub fn new(name: &str, rows: usize, seats: usize, price: Money) -> Hall {
        Hall {
            name: name.to_string(),
            rows: (0..rows).map(|_| Row::new(seats)).collect(),
            price,
            sold: 0,
        }
    }

    /// Продаёт место; ряд и место считаются с единицы.
    pub fn sell(&mut self, row: usize, seat: usize) -> Result<Money, SellError> {
        let taken = row
            .checked_sub(1)
            .and_then(|r| self.rows.get_mut(r))
            .and_then(|r| r.take(seat))
            .ok_or(SellError::NoSuchSeat { row, seat })?;
        if !taken {
            return Err(SellError::AlreadySold { row, seat });
        }
        self.sold += 1;
        Ok(self.price)
    }

    /// Сколько мест продано.
    pub fn sold(&self) -> usize {
        self.sold
    }

    /// Выручка зала.
    pub fn revenue(&self) -> Money {
        self.price.times(self.sold)
    }

    /// Сколько свободных мест в каждом ряду, по порядку рядов.
    pub fn free_by_row(&self) -> Vec<usize> {
        self.rows.iter().map(Row::free).collect()
    }

    /// Строка для отчёта кассы.
    pub fn summary(&self) -> String {
        report::line(&self.name, self.sold, self.revenue())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_sold_seats() {
        let mut hall = Hall::new("Зал 1", 2, 3, Money::rubles(400));
        assert_eq!(hall.sell(1, 2), Ok(Money::rubles(400)));
        assert_eq!(hall.sell(1, 2), Err(SellError::AlreadySold { row: 1, seat: 2 }));
        assert_eq!(hall.sell(3, 1), Err(SellError::NoSuchSeat { row: 3, seat: 1 }));
        assert_eq!(hall.sold(), 1);
        assert_eq!(hall.free_by_row(), [2, 3]);
        assert_eq!(hall.summary(), "Зал 1: продано 1, выручка 400,00 ₽");
    }
}
