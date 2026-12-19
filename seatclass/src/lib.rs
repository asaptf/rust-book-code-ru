//! Категории мест в зале и их цены.
//!
//! Крейт подключают касса, сайт и мобильное приложение: всё, что видно снаружи, —
//! публичный API, и меняется только по правилам SemVer.

use std::fmt;
use std::str::FromStr;

/// Категория места.
///
/// С 0.4.0 перечисление `#[non_exhaustive]`: следующая категория не сломает тех, кто
/// подключил крейт, но в их `match` нужна ветка `_`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SeatKind {
    /// Обычное кресло.
    Standard,
    /// Кресло повышенной комфортности.
    Vip,
    /// Место для зрителя на коляске.
    Wheelchair,
    /// Диван для двоих. Одна буква на схеме, цена двух обычных мест.
    Sofa,
}

/// Цена в копейках.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Price(pub u64);

impl fmt::Display for Price {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{:02} ₽", self.0 / 100, self.0 % 100)
    }
}

/// Тариф сеанса: цена обычного места.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tariff {
    /// Цена обычного места.
    pub standard: Price,
}

impl Tariff {
    /// Цена места этой категории по тарифу.
    ///
    /// ```
    /// use seatclass::{Price, SeatKind, Tariff};
    /// let t = Tariff { standard: Price(40000) };
    /// assert_eq!(t.price(SeatKind::Vip), Price(60000));
    /// ```
    pub fn price(&self, kind: SeatKind) -> Price {
        match kind {
            SeatKind::Standard | SeatKind::Wheelchair => self.standard,
            SeatKind::Vip => Price(self.standard.0 * 3 / 2),
            SeatKind::Sofa => Price(self.standard.0 * 2),
        }
    }
}

/// Ошибка разбора категории.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownKind(pub char);

impl fmt::Display for UnknownKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "неизвестная категория места: {:?}", self.0)
    }
}

impl std::error::Error for UnknownKind {}

impl FromStr for SeatKind {
    type Err = UnknownKind;

    /// Буква со схемы зала: `S` — обычное, `V` — VIP, `W` — для коляски, `D` — диван.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "S" => Ok(SeatKind::Standard),
            "V" => Ok(SeatKind::Vip),
            "W" => Ok(SeatKind::Wheelchair),
            "D" => Ok(SeatKind::Sofa),
            other => Err(UnknownKind(other.chars().next().unwrap_or(' '))),
        }
    }
}

/// Сколько мест каждой категории в ряду, записанном буквами: `"SSVVSS"`.
pub fn count(row: &str) -> Result<Counts, UnknownKind> {
    let mut counts = Counts::default();
    for c in row.chars() {
        match c.to_string().parse()? {
            SeatKind::Standard => counts.standard += 1,
            SeatKind::Vip => counts.vip += 1,
            SeatKind::Wheelchair => counts.wheelchair += 1,
            SeatKind::Sofa => counts.sofa += 1,
        }
    }
    Ok(counts)
}

/// Число мест по категориям.
///
/// С 0.4.0 структура `#[non_exhaustive]`: снаружи её нельзя собрать литералом, даже с
/// `..Counts::default()`, — только взять готовую и читать или менять поля. Зато новое
/// поле больше не ломает чужой код.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Counts {
    /// Обычные.
    pub standard: u32,
    /// VIP.
    pub vip: u32,
    /// Для коляски.
    pub wheelchair: u32,
    /// Диваны: каждый считается один раз, хотя на нём два зрителя.
    pub sofa: u32,
}
