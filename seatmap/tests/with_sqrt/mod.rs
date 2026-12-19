//! Исходная версия seatmap на std: HashMap и расстояние через sqrt. Эталон для теста
//! `same_as_std`: no_std-версия должна выбирать те же места.

#![allow(dead_code)]

use std::collections::HashMap;
use std::fmt;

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

impl std::error::Error for ParseError {}

/// Зал.
#[derive(Debug, Clone)]
pub struct Layout {
    rows: Vec<Vec<Cell>>,
    seats: HashMap<String, (usize, usize)>,
}

/// Разбирает схему зала. Пустые строки в начале и в конце не считаются рядами.
pub fn parse(text: &str) -> Result<Layout, ParseError> {
    let lines: Vec<&str> = text.trim_matches('\n').split('\n').collect();
    if lines.iter().all(|l| l.trim().is_empty()) {
        return Err(ParseError { row: 0, message: "пустая схема".to_string() });
    }
    let mut rows = Vec::new();
    let mut seats = HashMap::new();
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
        let width = self.rows.iter().map(Vec::len).max().unwrap_or(0) as f64;
        let cx = (width - 1.0) / 2.0;
        let cy = (self.rows.len() as f64 - 1.0) * 2.0 / 3.0;
        let mut best: Option<(f64, String)> = None;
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
                let d = ((x as f64 - cx).powi(2) + (r as f64 - cy).powi(2)).sqrt();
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
    pub fn print(&self) {
        for (r, line) in self.render().lines().enumerate() {
            println!("{:>3} |{line}|", r + 1);
        }
    }
}
