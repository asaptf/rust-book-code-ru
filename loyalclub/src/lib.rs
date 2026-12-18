//! Клуб постоянных зрителей: бонусы, залы, афиша.
//!
//! В исходной версии все три функции не компилировались: E0502, E0499 и E0515.
//! Здесь они исправлены так, чтобы не понадобились `clone`, `RefCell` и `'static`.

use std::cmp::Ordering;

/// Зритель клуба.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guest {
    pub id: u32,
    pub name: String,
    pub visits: u32,
}

/// Клуб: зрители и журнал начисленных бонусов.
#[derive(Debug, Default)]
pub struct Club {
    pub guests: Vec<Guest>,
    pub bonus_log: Vec<u32>,
    pub points_issued: u64,
}

/// Журнал бонусов отдельно от списка зрителей: его можно менять, пока список читают.
struct Ledger<'a> {
    log: &'a mut Vec<u32>,
    issued: &'a mut u64,
}

impl Ledger<'_> {
    fn award(&mut self, id: u32) {
        self.log.push(id);
        *self.issued += 100;
    }
}

impl Club {
    /// Начисляет по 100 баллов каждому, у кого не меньше 10 посещений.
    pub fn give_bonuses(&mut self) {
        // E0502 был из-за `self.award(..)`: метод берёт `&mut self` целиком, а цикл
        // уже держит `&self.guests`. Разбираем структуру на поля: заимствования
        // разных полей компилятор считает независимыми.
        let Club { guests, bonus_log, points_issued } = self;
        let mut ledger = Ledger { log: bonus_log, issued: points_issued };
        for guest in guests.iter().filter(|g| g.visits >= 10) {
            ledger.award(guest.id);
        }
    }
}

/// Зал: номер и список занятых мест.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hall {
    pub number: u32,
    pub taken: Vec<u32>,
}

/// Почему зрителей не перенесли.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveError {
    /// `from` и `to` — один и тот же зал.
    SameHall,
    /// Такого индекса нет в списке залов.
    NoSuchHall(usize),
}

/// Переносит все занятые места из зала `from` в зал `to` (индексы в `halls`).
///
/// ```
/// use loyalclub::{Hall, MoveError, move_audience};
///
/// let mut halls = [Hall { number: 1, taken: vec![5] }, Hall { number: 2, taken: vec![] }];
/// assert_eq!(move_audience(&mut halls, 0, 1), Ok(()));
/// assert_eq!(halls[1].taken, [5]);
/// assert_eq!(move_audience(&mut halls, 1, 1), Err(MoveError::SameHall));
/// assert_eq!(move_audience(&mut halls, 0, 7), Err(MoveError::NoSuchHall(7)));
/// ```
pub fn move_audience(halls: &mut [Hall], from: usize, to: usize) -> Result<(), MoveError> {
    for index in [from, to] {
        if index >= halls.len() {
            return Err(MoveError::NoSuchHall(index));
        }
    }
    // E0499: два `&mut` в один срез. `split_at_mut` режет срез на две
    // непересекающиеся части, и в каждой можно взять свой `&mut`.
    // (`get_disjoint_mut` делает то же короче, но он стабилен с Rust 1.86,
    // а у workspace MSRV 1.85.)
    // Индексы проверены выше, поэтому `[ ]` ниже не выйдет за границы.
    let (source, target) = match from.cmp(&to) {
        Ordering::Equal => return Err(MoveError::SameHall),
        Ordering::Less => {
            let (left, right) = halls.split_at_mut(to);
            (&mut left[from], &mut right[0])
        }
        Ordering::Greater => {
            let (left, right) = halls.split_at_mut(from);
            (&mut right[0], &mut left[to])
        }
    };
    target.taken.append(&mut source.taken);
    Ok(())
}

/// Афиша: названия фильмов.
#[derive(Debug, Default)]
pub struct Poster {
    pub films: Vec<String>,
}

impl Poster {
    /// Самое длинное название, крупными буквами, для баннера.
    ///
    /// E0515: прописные буквы — новая строка, её нет в `self`, и ссылку на неё
    /// вернуть нельзя. Возвращаем `String`. Пустая афиша — пустая строка.
    pub fn banner(&self) -> String {
        self.films
            .iter()
            .map(|title| title.to_uppercase())
            .max_by_key(|title| title.chars().count())
            .unwrap_or_default()
    }
}
