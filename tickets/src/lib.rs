//! Виды билетов и состояния мест в ряду. Глава 11: перечисления и `match`.

use std::fmt;

/// Деньги в копейках, как в главе 10.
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
    /// Полный билет.
    Adult,
    /// Студенческий, по студенческому билету.
    Student,
    /// Детский: до 6 лет бесплатно, старше — половина цены.
    Child { age: u8 },
    /// Пригласительный, бесплатно.
    Invitation,
}

impl Ticket {
    /// Скидка в процентах.
    pub fn discount(self) -> u8 {
        match self {
            Ticket::Adult => 0,
            Ticket::Student => 15,
            Ticket::Child { age } if age < 6 => 100,
            Ticket::Child { .. } => 50,
            Ticket::Invitation => 100,
        }
    }

    /// Нужно ли на входе показать документ.
    pub fn needs_document(self) -> bool {
        match self {
            Ticket::Student | Ticket::Child { .. } => true,
            Ticket::Adult | Ticket::Invitation => false,
        }
    }

    /// Название для чека.
    pub fn label(self) -> &'static str {
        match self {
            Ticket::Adult => "взрослый",
            Ticket::Student => "студенческий",
            Ticket::Child { .. } => "детский",
            Ticket::Invitation => "пригласительный",
        }
    }
}

/// Состояние места. Каждому состоянию — только свои данные.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Seat {
    /// Свободно.
    Free,
    /// Забронировано на имя.
    Reserved { name: String },
    /// Продано: какой билет и сколько заплатили.
    Sold { ticket: Ticket, paid: Money },
}

/// Ряд мест.
#[derive(Debug, Clone)]
pub struct Row {
    seats: Vec<Seat>,
}

impl Row {
    /// Ряд из `len` свободных мест.
    pub fn new(len: usize) -> Row {
        Row { seats: vec![Seat::Free; len] }
    }

    /// Место по номеру, если оно есть.
    pub fn seat(&self, i: usize) -> Option<&Seat> {
        self.seats.get(i)
    }

    /// Бронирует свободное место. `false`, если места нет или оно не свободно.
    pub fn reserve(&mut self, i: usize, name: &str) -> bool {
        match self.seats.get_mut(i) {
            Some(seat @ Seat::Free) => {
                *seat = Seat::Reserved { name: name.to_string() };
                true
            }
            _ => false,
        }
    }

    /// Продаёт свободное или забронированное место. Возвращает цену.
    pub fn sell(&mut self, i: usize, ticket: Ticket, base: Money) -> Option<Money> {
        let seat = self.seats.get_mut(i)?;
        if let Seat::Sold { .. } = seat {
            return None;
        }
        let paid = base.percent_off(ticket.discount());
        *seat = Seat::Sold { ticket, paid };
        Some(paid)
    }

    /// Отменяет бронь или продажу. Возвращает сумму к возврату:
    /// `Some(Money::ZERO)` для брони, `None`, если отменять нечего.
    pub fn cancel(&mut self, i: usize) -> Option<Money> {
        let seat = self.seats.get_mut(i)?;
        let refund = match seat {
            Seat::Free => return None,
            Seat::Reserved { .. } => Money::ZERO,
            Seat::Sold { paid, .. } => *paid,
        };
        *seat = Seat::Free;
        Some(refund)
    }

    /// Выручка ряда.
    pub fn revenue(&self) -> Money {
        let mut total = Money::ZERO;
        for seat in &self.seats {
            if let Seat::Sold { paid, .. } = seat {
                total = total.plus(*paid);
            }
        }
        total
    }

    /// Ряд одной строкой: `.` свободно, `r` бронь, `x` продано.
    pub fn render(&self) -> String {
        self.seats
            .iter()
            .map(|seat| match seat {
                Seat::Free => '.',
                Seat::Reserved { .. } => 'r',
                Seat::Sold { .. } => 'x',
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discounts() {
        assert_eq!(Ticket::Adult.discount(), 0);
        assert_eq!(Ticket::Child { age: 5 }.discount(), 100);
        assert_eq!(Ticket::Child { age: 6 }.discount(), 50);
        assert!(Ticket::Student.needs_document());
        assert!(!Ticket::Invitation.needs_document());
    }

    #[test]
    fn reserved_seat_can_be_sold_but_not_reserved_again() {
        let mut row = Row::new(3);
        assert!(row.reserve(1, "Иванов"));
        assert!(!row.reserve(1, "Петров"));
        let base = Money::rubles(400);
        assert_eq!(row.sell(1, Ticket::Student, base), Some(Money::rubles(340)));
        assert_eq!(row.sell(1, Ticket::Adult, base), None);
        assert_eq!(row.render(), ".x.");
    }

    #[test]
    fn cancel_refunds_what_was_paid() {
        let mut row = Row::new(2);
        row.sell(0, Ticket::Child { age: 8 }, Money::rubles(400));
        row.reserve(1, "Сидорова");
        assert_eq!(row.revenue(), Money::rubles(200));
        assert_eq!(row.cancel(0), Some(Money::rubles(200)));
        assert_eq!(row.cancel(1), Some(Money::ZERO));
        assert_eq!(row.cancel(1), None);
        assert_eq!(row.cancel(9), None);
        assert_eq!(row.revenue(), Money::ZERO);
    }
}
