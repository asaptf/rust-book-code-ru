//! Сеанс в кинотеатре: зал, цена билета и выручка. Глава 10 собирает
//! данные прошлых глав в структуры и превращает функции в методы.

use std::fmt;

/// Деньги в копейках. Поле закрыто: снаружи нельзя создать `Money`
/// из произвольного числа и нельзя случайно сложить деньги с местами.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Money(u64);

impl Money {
    /// Ноль рублей.
    pub const ZERO: Money = Money(0);

    /// Целое число рублей.
    pub fn rubles(rubles: u32) -> Money {
        Money(u64::from(rubles) * 100)
    }

    /// Сумма в копейках.
    pub fn kopecks(self) -> u64 {
        self.0
    }

    /// Сумма двух денег.
    pub fn plus(self, other: Money) -> Money {
        Money(self.0 + other.0)
    }

    /// Цена со скидкой `percent` процентов. Копейки округляются вниз,
    /// в пользу зрителя. Скидка больше 100% считается за 100%.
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

/// Зал: название и места, `true` значит «занято».
#[derive(Debug, Clone)]
pub struct Hall {
    name: String,
    seats: Vec<Vec<bool>>,
}

impl Hall {
    /// Пустой зал на `rows` рядов по `cols` мест.
    pub fn new(name: &str, rows: usize, cols: usize) -> Hall {
        Hall { name: name.to_string(), seats: vec![vec![false; cols]; rows] }
    }

    /// Название зала.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Сколько мест свободно.
    pub fn free_seats(&self) -> usize {
        self.seats.iter().map(|row| row.iter().filter(|&&taken| !taken).count()).sum()
    }

    /// Занимает место. `false`, если места нет или оно уже занято.
    pub fn take(&mut self, row: usize, col: usize) -> bool {
        match self.seats.get_mut(row).and_then(|r| r.get_mut(col)) {
            Some(seat) if !*seat => {
                *seat = true;
                true
            }
            _ => false,
        }
    }
}

/// Сеанс: фильм, зал, цена билета и выручка.
#[derive(Debug)]
pub struct Show {
    title: String,
    time: String,
    hall: Hall,
    price: Money,
    revenue: Money,
}

impl Show {
    /// Начать сборку сеанса. Без зала и цены сеанс не собрать.
    pub fn builder(title: &str) -> ShowBuilder {
        ShowBuilder {
            title: title.to_string(),
            time: String::from("00:00"),
            hall: None,
            price: None,
        }
    }

    /// Название фильма.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Зал, только для чтения.
    pub fn hall(&self) -> &Hall {
        &self.hall
    }

    /// Выручка сеанса.
    pub fn revenue(&self) -> Money {
        self.revenue
    }

    /// Продаёт билет на место со скидкой `percent` процентов и возвращает
    /// цену. `None`, если место занято или его нет.
    pub fn sell(&mut self, row: usize, col: usize, percent: u8) -> Option<Money> {
        if !self.hall.take(row, col) {
            return None;
        }
        let paid = self.price.percent_off(percent);
        self.revenue = self.revenue.plus(paid);
        Some(paid)
    }

    /// Строка для афиши.
    pub fn summary(&self) -> String {
        format!("{} «{}», {}, билет {}", self.time, self.title, self.hall.name(), self.price)
    }
}

/// Сборщик сеанса: необязательные параметры задаются цепочкой вызовов.
#[derive(Debug)]
pub struct ShowBuilder {
    title: String,
    time: String,
    hall: Option<Hall>,
    price: Option<Money>,
}

impl ShowBuilder {
    /// Время начала, по умолчанию `00:00`.
    pub fn time(mut self, time: &str) -> ShowBuilder {
        self.time = time.to_string();
        self
    }

    /// Зал сеанса.
    pub fn hall(mut self, hall: Hall) -> ShowBuilder {
        self.hall = Some(hall);
        self
    }

    /// Цена билета.
    pub fn price(mut self, price: Money) -> ShowBuilder {
        self.price = Some(price);
        self
    }

    /// Готовый сеанс или `None`, если не задан зал или цена.
    pub fn build(self) -> Option<Show> {
        Some(Show {
            title: self.title,
            time: self.time,
            hall: self.hall?,
            price: self.price?,
            revenue: Money::ZERO,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn money_displays_rubles_and_kopecks() {
        assert_eq!(Money::rubles(350).to_string(), "350,00 ₽");
        assert_eq!(Money::rubles(350).percent_off(15).to_string(), "297,50 ₽");
    }

    #[test]
    fn discount_rounds_down() {
        // 333,33 ₽ − 15% = 283,3305 ₽ → 283,33 ₽
        assert_eq!(Money(33_333).percent_off(15), Money(28_333));
        assert_eq!(Money::rubles(100).percent_off(200), Money::ZERO);
    }

    #[test]
    fn seat_is_sold_once() {
        let mut show = Show::builder("Сталкер")
            .hall(Hall::new("Зал 1", 2, 3))
            .price(Money::rubles(400))
            .build()
            .expect("зал и цена заданы");
        assert_eq!(show.sell(0, 1, 0), Some(Money::rubles(400)));
        assert_eq!(show.sell(0, 1, 0), None);
        assert_eq!(show.sell(5, 0, 0), None);
        assert_eq!(show.sell(1, 2, 50), Some(Money::rubles(200)));
        assert_eq!(show.revenue(), Money::rubles(600));
        assert_eq!(show.hall().free_seats(), 4);
    }

    #[test]
    fn builder_needs_hall_and_price() {
        assert!(Show::builder("Брат").price(Money::rubles(300)).build().is_none());
        assert!(Show::builder("Брат").hall(Hall::new("Зал 2", 1, 1)).build().is_none());
    }
}
