//! Касса кинотеатра на коллекциях стандартной библиотеки. Глава 13.
//!
//! - `BTreeMap` — сеансы, упорядоченные по времени;
//! - `HashMap` — брони по имени зрителя;
//! - `HashSet` — занятые места;
//! - `VecDeque` — лист ожидания.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::fmt;

/// Время сеанса в минутах от полуночи.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Time(u16);

impl Time {
    /// Время `hours:minutes`.
    pub fn at(hours: u8, minutes: u8) -> Time {
        Time(u16::from(hours) * 60 + u16::from(minutes))
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.0 / 60, self.0 % 60)
    }
}

/// Место в зале: ряд и номер, оба с единицы.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Seat {
    pub row: u8,
    pub number: u8,
}

impl fmt::Display for Seat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.row, self.number)
    }
}

/// Почему не удалось забронировать.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookError {
    /// Место уже занято.
    Taken(Seat),
}

impl fmt::Display for BookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BookError::Taken(seat) => write!(f, "место {seat} уже занято"),
        }
    }
}

impl std::error::Error for BookError {}

/// Афиша одного зала.
#[derive(Debug, Default)]
pub struct Schedule {
    shows: BTreeMap<Time, String>,
}

impl Schedule {
    /// Ставит фильм на время. Если на это время уже стоял фильм, возвращает его.
    pub fn add(&mut self, time: Time, title: &str) -> Option<String> {
        self.shows.insert(time, title.to_string())
    }

    /// Все сеансы начиная с `from`, по времени.
    pub fn from(&self, from: Time) -> Vec<(Time, &str)> {
        self.shows.range(from..).map(|(time, title)| (*time, title.as_str())).collect()
    }

    /// Ближайший сеанс не раньше `now`.
    pub fn next(&self, now: Time) -> Option<(Time, &str)> {
        self.from(now).first().copied()
    }
}

/// Брони на один сеанс.
#[derive(Debug, Default)]
pub struct Bookings {
    by_name: HashMap<String, Vec<Seat>>,
    taken: HashSet<Seat>,
    waitlist: VecDeque<String>,
}

impl Bookings {
    /// Бронирует место на имя зрителя.
    pub fn book(&mut self, name: &str, seat: Seat) -> Result<(), BookError> {
        if !self.taken.insert(seat) {
            return Err(BookError::Taken(seat));
        }
        self.by_name.entry(name.to_string()).or_default().push(seat);
        Ok(())
    }

    /// Места зрителя, если он что-то бронировал.
    pub fn seats_of(&self, name: &str) -> Option<&[Seat]> {
        self.by_name.get(name).map(Vec::as_slice)
    }

    /// Занято ли место.
    pub fn is_taken(&self, seat: Seat) -> bool {
        self.taken.contains(&seat)
    }

    /// Ставит зрителя в конец листа ожидания, если его там ещё нет.
    pub fn wait(&mut self, name: &str) {
        if !self.waitlist.iter().any(|waiting| waiting == name) {
            self.waitlist.push_back(name.to_string());
        }
    }

    /// Снимает все брони зрителя. Освободившиеся места по одному отдаёт тем,
    /// кто дольше всех ждёт. Возвращает, кому какое место досталось.
    pub fn cancel(&mut self, name: &str) -> Vec<(String, Seat)> {
        let Some(seats) = self.by_name.remove(name) else {
            return Vec::new();
        };
        let mut given = Vec::new();
        for seat in seats {
            self.taken.remove(&seat);
            if let Some(next) = self.waitlist.pop_front() {
                self.taken.insert(seat);
                self.by_name.entry(next.clone()).or_default().push(seat);
                given.push((next, seat));
            }
        }
        given
    }

    /// Сколько мест у каждого зрителя, по алфавиту.
    pub fn report(&self) -> Vec<(&str, usize)> {
        let mut rows: Vec<(&str, usize)> =
            self.by_name.iter().map(|(name, seats)| (name.as_str(), seats.len())).collect();
        rows.sort_unstable();
        rows
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seat(row: u8, number: u8) -> Seat {
        Seat { row, number }
    }

    #[test]
    fn schedule_is_ordered_by_time() {
        let mut day = Schedule::default();
        day.add(Time::at(21, 45), "Солярис");
        day.add(Time::at(12, 0), "Зеркало");
        day.add(Time::at(19, 30), "Сталкер");
        let titles: Vec<&str> = day.from(Time::at(13, 0)).iter().map(|s| s.1).collect();
        assert_eq!(titles, ["Сталкер", "Солярис"]);
        assert_eq!(day.next(Time::at(22, 0)), None);
    }

    #[test]
    fn seat_cannot_be_booked_twice() {
        let mut b = Bookings::default();
        assert_eq!(b.book("Анна", seat(3, 5)), Ok(()));
        assert_eq!(b.book("Борис", seat(3, 5)), Err(BookError::Taken(seat(3, 5))));
        assert_eq!(b.seats_of("Борис"), None);
    }

    #[test]
    fn cancelled_seats_go_to_the_waitlist_in_order() {
        let mut b = Bookings::default();
        b.book("Анна", seat(1, 1)).unwrap();
        b.book("Анна", seat(1, 2)).unwrap();
        b.wait("Борис");
        b.wait("Вера");
        b.wait("Борис");
        let given = b.cancel("Анна");
        assert_eq!(given, [("Борис".to_string(), seat(1, 1)), ("Вера".to_string(), seat(1, 2))]);
        assert_eq!(b.report(), [("Борис", 1), ("Вера", 1)]);
    }
}
