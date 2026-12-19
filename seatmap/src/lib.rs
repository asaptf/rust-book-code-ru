//! Раскладка зала: текстовая схема → карта мест.
//!
//! Схема — строка на ряд: `.` — свободное место, `x` — занятое, пробел — проход.
//! Ряды нумеруются с 1 от экрана. Места в ряду нумеруются с 1 слева, проходы не
//! считаются. Подпись места — «ряд-место», например `3-7`.
//!
//! Крейт работает без стандартной библиотеки: ему нужна только куча (`alloc`). Печать в
//! терминал — за фичей `std`, она включена по умолчанию.

#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt;

/// Клетка схемы.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    /// Свободное место.
    Free,
    /// Занятое место.
    Taken,
    /// Проход.
    Aisle,
}

/// Ошибка разбора схемы.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// Номер ряда с 1; 0 — ошибка всей схемы.
    pub row: usize,
    /// Что не так.
    pub message: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.row == 0 {
            write!(f, "{}", self.message)
        } else {
            write!(f, "ряд {}: {}", self.row, self.message)
        }
    }
}

impl core::error::Error for ParseError {}

/// Зал.
#[derive(Debug, Clone)]
pub struct Layout {
    rows: Vec<Vec<Cell>>,
    // BTreeMap, а не HashMap: HashMap нет в alloc, ему нужен источник случайности из std.
    seats: BTreeMap<String, (usize, usize)>,
}

/// Разбирает схему зала. Пустые строки в начале и в конце не считаются рядами.
pub fn parse(text: &str) -> Result<Layout, ParseError> {
    let lines: Vec<&str> = text.trim_matches('\n').split('\n').collect();
    if lines.iter().all(|l| l.trim().is_empty()) {
        return Err(ParseError { row: 0, message: "пустая схема".to_string() });
    }
    let mut rows = Vec::new();
    let mut seats = BTreeMap::new();
    for (r, line) in lines.iter().enumerate() {
        let line = line.trim_end_matches('\r');
        let mut cells = Vec::new();
        let mut number = 0;
        for (x, c) in line.chars().enumerate() {
            let cell = match c {
                '.' => Cell::Free,
                'x' => Cell::Taken,
                ' ' => Cell::Aisle,
                other => {
                    return Err(ParseError {
                        row: r + 1,
                        message: format!("неизвестный символ {other:?} в позиции {}", x + 1),
                    });
                }
            };
            if cell != Cell::Aisle {
                number += 1;
                seats.insert(format!("{}-{}", r + 1, number), (r, x));
            }
            cells.push(cell);
        }
        if number == 0 {
            return Err(ParseError {
                row: r + 1, message: "в ряду нет мест".to_string()
            });
        }
        rows.push(cells);
    }
    Ok(Layout { rows, seats })
}

impl Layout {
    /// Число свободных мест.
    pub fn free_count(&self) -> usize {
        self.rows.iter().flatten().filter(|c| **c == Cell::Free).count()
    }

    /// Клетка места по подписи «ряд-место».
    pub fn cell(&self, label: &str) -> Option<Cell> {
        let &(r, x) = self.seats.get(label)?;
        Some(self.rows[r][x])
    }

    /// Занимает место. `Ok(false)` — уже было занято.
    pub fn take(&mut self, label: &str) -> Result<bool, String> {
        let &(r, x) = self.seats.get(label).ok_or_else(|| format!("нет места {label}"))?;
        let was_free = self.rows[r][x] == Cell::Free;
        self.rows[r][x] = Cell::Taken;
        Ok(was_free)
    }

    /// Лучшее свободное место: ближе всего к точке посередине ширины зала на двух третях
    /// глубины. Расстояние обычное, по прямой; клетка — квадрат со стороной 1, проходы
    /// занимают место. При равенстве — ряд ближе к экрану, потом место левее.
    pub fn best_free(&self) -> Option<String> {
        // Считаем в целых, умножив координаты на 6: центр (w - 1) / 2 и (n - 1) * 2 / 3
        // становится целым, и равные расстояния действительно равны. В f64 они могли
        // разойтись в последнем бите, и тогда побеждал не тот ряд, что по договору.
        // Корень не нужен: от него порядок не меняется, а sqrt всё равно нет в core.
        let width = self.rows.iter().map(Vec::len).max().unwrap_or(0) as i64;
        let cx6 = 3 * (width - 1);
        let cy6 = 4 * (self.rows.len() as i64 - 1);
        let mut best: Option<(i64, String)> = None;
        for (r, row) in self.rows.iter().enumerate() {
            let mut number = 0;
            for (x, cell) in row.iter().enumerate() {
                if *cell == Cell::Aisle {
                    continue;
                }
                number += 1;
                if *cell != Cell::Free {
                    continue;
                }
                let (dx, dy) = (6 * x as i64 - cx6, 6 * r as i64 - cy6);
                let d = dx * dx + dy * dy;
                if best.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    best = Some((d, format!("{}-{}", r + 1, number)));
                }
            }
        }
        best.map(|(_, label)| label)
    }

    /// Схема обратно в текст, ряд на строку.
    pub fn render(&self) -> String {
        let mut out = String::new();
        for row in &self.rows {
            for cell in row {
                out.push(match cell {
                    Cell::Free => '.',
                    Cell::Taken => 'x',
                    Cell::Aisle => ' ',
                });
            }
            out.push('\n');
        }
        out
    }

    /// Печатает схему с номерами рядов — для отладки в терминале.
    #[cfg(feature = "std")]
    pub fn print(&self) {
        for (r, line) in self.render().lines().enumerate() {
            std::println!("{:>3} |{line}|", r + 1);
        }
    }
}
