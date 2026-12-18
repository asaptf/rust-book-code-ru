//! Прайс-лист кинотеатра: импорт цен из текста без `f64` и без молчаливых потерь.

use std::fmt;

/// Цена одного фильма.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Price {
    /// Название фильма, без пробелов по краям.
    pub film: String,
    /// Цена в копейках.
    pub kopecks: u64,
}

/// Что не так с одной строкой прайса.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineError {
    /// Нет `;` или их больше одной.
    Shape,
    /// Пустое название фильма.
    NoFilm,
    /// Цена не похожа на «рубли[,копейки]».
    BadPrice,
    /// Цена не помещается в `u64` копеек.
    TooBig,
}

impl fmt::Display for LineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Shape => "ожидалась строка «фильм;цена»",
            Self::NoFilm => "пустое название фильма",
            Self::BadPrice => "цена должна быть вида 350, 350,5 или 350,50",
            Self::TooBig => "цена слишком большая",
        })
    }
}

/// Ошибка в строке с номером (с единицы).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportError {
    pub line: usize,
    pub error: LineError,
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "строка {}: {}", self.line, self.error)
    }
}

impl std::error::Error for ImportError {}

/// Разбирает цену в рублях в копейки, целочисленно.
///
/// Рубли — только цифры, копейки — одна или две цифры после `,` или `.`.
///
/// ```
/// use pricelist::{LineError, parse_kopecks};
///
/// assert_eq!(parse_kopecks("350,50"), Ok(35_050));
/// assert_eq!(parse_kopecks("0.29"), Ok(29));
/// assert_eq!(parse_kopecks("350,555"), Err(LineError::BadPrice));
/// ```
pub fn parse_kopecks(text: &str) -> Result<u64, LineError> {
    let (rubles, cents) = match text.split_once([',', '.']) {
        Some((rubles, cents)) => (rubles, cents),
        None => (text, "00"),
    };
    let all_digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !all_digits(rubles) || !all_digits(cents) || cents.len() > 2 {
        return Err(LineError::BadPrice);
    }
    // «350,5» — это 350 рублей 50 копеек, а не 5.
    let cents = if cents.len() == 1 { format!("{cents}0") } else { cents.to_string() };
    let rubles: u64 = rubles.parse().map_err(|_| LineError::TooBig)?;
    let cents: u64 = cents.parse().map_err(|_| LineError::BadPrice)?;
    rubles.checked_mul(100).and_then(|k| k.checked_add(cents)).ok_or(LineError::TooBig)
}

fn parse_line(line: &str) -> Result<Price, LineError> {
    let (film, price) = line.split_once(';').ok_or(LineError::Shape)?;
    if price.contains(';') {
        return Err(LineError::Shape);
    }
    let film = film.trim();
    if film.is_empty() {
        return Err(LineError::NoFilm);
    }
    Ok(Price { film: film.to_string(), kopecks: parse_kopecks(price.trim())? })
}

/// Импортирует прайс из строк «фильм;цена».
///
/// Пустые строки пропускаются. Если хоть одна строка плохая, возвращает
/// ошибки всех плохих строк, а не только первой: прайс правят за один заход.
///
/// ```
/// use pricelist::{ImportError, LineError, import};
///
/// let prices = import("Дюна;350,50\n\nБрат;300").unwrap();
/// assert_eq!(prices.len(), 2);
///
/// let errors = import("Дюна;350,50\nБрат\nМульт;-5").unwrap_err();
/// assert_eq!(errors, [
///     ImportError { line: 2, error: LineError::Shape },
///     ImportError { line: 3, error: LineError::BadPrice },
/// ]);
/// ```
pub fn import(text: &str) -> Result<Vec<Price>, Vec<ImportError>> {
    let mut prices = Vec::new();
    let mut errors = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match parse_line(line) {
            Ok(price) => prices.push(price),
            Err(error) => errors.push(ImportError { line: index + 1, error }),
        }
    }
    if errors.is_empty() { Ok(prices) } else { Err(errors) }
}

/// Сколько стоит купить по одному билету на каждый фильм из списка.
///
/// `None`, если сумма не помещается в `u64`.
pub fn total(prices: &[Price]) -> Option<u64> {
    prices.iter().try_fold(0_u64, |sum, p| sum.checked_add(p.kopecks))
}
