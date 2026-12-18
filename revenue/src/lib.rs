//! Выручка кинотеатра: продажи, сеансы по расписанию и два способа сложить числа.

/// Продажа: сколько мест и по какой цене (в копейках) купили на фильм.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale {
    pub film: String,
    pub seats: u32,
    pub price: u32,
}

impl Sale {
    /// Сумма продажи в копейках.
    pub fn amount(&self) -> u64 {
        u64::from(self.seats) * u64::from(self.price)
    }
}

/// Сумма цен циклом по индексам, как в C.
#[expect(clippy::needless_range_loop, reason = "сравниваем с итератором в главе 18")]
#[inline(never)]
pub fn sum_loop(prices: &[u32]) -> u64 {
    let mut total = 0;
    for i in 0..prices.len() {
        total += u64::from(prices[i]);
    }
    total
}

/// Та же сумма итератором.
#[inline(never)]
pub fn sum_iter(prices: &[u32]) -> u64 {
    prices.iter().map(|&p| u64::from(p)).sum()
}

/// Выручка по фильму: только продажи с этим названием.
pub fn film_revenue(sales: &[Sale], film: &str) -> u64 {
    sales.iter().filter(|s| s.film == film).map(Sale::amount).sum()
}

/// Цена со скидкой: замыкание запоминает процент.
pub fn discount(percent: u32) -> impl Fn(u32) -> u32 {
    move |price| price - price * percent / 100
}

/// Начала сеансов: от `first` до `last` включительно с шагом `step`, в минутах от полуночи.
#[derive(Debug, Clone)]
pub struct Showtimes {
    next: u32,
    last: u32,
    step: u32,
}

impl Showtimes {
    pub fn new(first: u32, last: u32, step: u32) -> Showtimes {
        Showtimes { next: first, last, step: step.max(1) }
    }
}

impl Iterator for Showtimes {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.next > self.last {
            return None;
        }
        let current = self.next;
        match current.checked_add(self.step) {
            Some(next) => self.next = next,
            // Следующий сеанс не помещается в u32: закрываем диапазон.
            None => self.last = current - 1,
        }
        Some(current)
    }
}

/// «10:05» из 605 минут.
pub fn clock(minutes: u32) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loop_and_iterator_agree() {
        let prices = [40_000, 34_000, u32::MAX, 0];
        assert_eq!(sum_loop(&prices), sum_iter(&prices));
        assert_eq!(sum_iter(&[]), 0);
    }

    #[test]
    fn showtimes_stop_at_last() {
        let times: Vec<String> = Showtimes::new(600, 900, 135).map(clock).collect();
        assert_eq!(times, ["10:00", "12:15", "14:30"]);
        assert_eq!(Showtimes::new(600, 600, 0).count(), 1);
        assert_eq!(Showtimes::new(u32::MAX - 10, u32::MAX, 7).count(), 2);
    }

    #[test]
    fn discount_keeps_percent() {
        let student = discount(15);
        assert_eq!(student(40_000), 34_000);
        assert_eq!(student(100), 85);
    }
}
