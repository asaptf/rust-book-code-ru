//! Смешанный чек кассы: билеты, буфет и купоны в одном списке.

use std::fmt;

/// Деньги в копейках; может быть отрицательной (скидка по купону).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Money(i64);

impl Money {
    /// Целое число рублей.
    pub fn rubles(rubles: i32) -> Money {
        Money(i64::from(rubles) * 100)
    }

    /// Сумма двух денег.
    pub fn plus(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        let abs = self.0.unsigned_abs();
        write!(f, "{sign}{},{:02} ₽", abs / 100, abs % 100)
    }
}

/// Позиция чека.
pub trait Item {
    /// Цена позиции; у купона отрицательная.
    fn price(&self) -> Money;

    /// Название для чека.
    fn label(&self) -> String;
}

/// Билет на сеанс.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub film: String,
    pub price: Money,
}

impl Item for Ticket {
    fn price(&self) -> Money {
        self.price
    }

    fn label(&self) -> String {
        format!("билет «{}»", self.film)
    }
}

/// Товар из буфета.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snack {
    pub name: String,
    pub price: Money,
}

impl Item for Snack {
    fn price(&self) -> Money {
        self.price
    }

    fn label(&self) -> String {
        self.name.clone()
    }
}

/// Купон на фиксированную скидку.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coupon {
    pub code: String,
    pub discount: Money,
}

impl Item for Coupon {
    fn price(&self) -> Money {
        Money(-self.discount.0)
    }

    fn label(&self) -> String {
        format!("купон {}", self.code)
    }
}

/// Чек из позиций разных типов.
#[derive(Default)]
pub struct Receipt {
    items: Vec<Box<dyn Item>>,
}

impl Receipt {
    /// Добавляет позицию любого типа, реализующего [`Item`].
    pub fn add(&mut self, item: impl Item + 'static) -> &mut Receipt {
        self.items.push(Box::new(item));
        self
    }

    /// Итог чека.
    pub fn total(&self) -> Money {
        self.items.iter().fold(Money::default(), |sum, item| sum.plus(item.price()))
    }

    /// Чек целиком: строка на позицию и итог.
    pub fn render(&self) -> String {
        let mut text = String::new();
        for item in &self.items {
            text.push_str(&format!("{:<24}{:>12}\n", item.label(), item.price().to_string()));
        }
        text.push_str(&format!("{:<24}{:>12}", "итого", self.total().to_string()));
        text
    }
}

/// Та же позиция, но перечислением: набор вариантов закрыт.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Ticket(Ticket),
    Snack(Snack),
    Coupon(Coupon),
}

impl Item for Line {
    fn price(&self) -> Money {
        match self {
            Line::Ticket(t) => t.price(),
            Line::Snack(s) => s.price(),
            Line::Coupon(c) => c.price(),
        }
    }

    fn label(&self) -> String {
        match self {
            Line::Ticket(t) => t.label(),
            Line::Snack(s) => s.label(),
            Line::Coupon(c) => c.label(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn popcorn() -> Snack {
        Snack { name: "попкорн".to_string(), price: Money::rubles(260) }
    }

    #[test]
    fn mixed_receipt_sums_all_items() {
        let mut receipt = Receipt::default();
        receipt
            .add(Ticket { film: "Сталкер".to_string(), price: Money::rubles(400) })
            .add(popcorn())
            .add(Coupon { code: "КИНО100".to_string(), discount: Money::rubles(100) });
        assert_eq!(receipt.total(), Money::rubles(560));
    }

    #[test]
    fn enum_and_trait_object_agree() {
        let lines = [
            Line::Snack(popcorn()),
            Line::Coupon(Coupon { code: "A".to_string(), discount: Money::rubles(60) }),
        ];
        let mut receipt = Receipt::default();
        for line in lines.clone() {
            receipt.add(line);
        }
        let by_enum = lines.iter().fold(Money::default(), |sum, l| sum.plus(l.price()));
        assert_eq!(receipt.total(), by_enum);
        assert_eq!(format!("{}", Money::rubles(-60)), "-60,00 ₽");
    }
}
