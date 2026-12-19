//! Расписание сеансов из текстового файла.
//!
//! Формат: одна строка — один сеанс, поля через `;`:
//! `2026-12-19 19:30;Дюна;1;155` — начало, фильм, зал, длительность в минутах.
//! Пустые строки и строки, начинающиеся с `#`, пропускаются.

use std::fmt;

/// Сеанс.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    /// Начало в виде `ГГГГ-ММ-ДД ЧЧ:ММ`; строки такого вида сортируются как даты.
    pub start: String,
    pub film: String,
    pub hall: u32,
    pub minutes: u32,
}

impl Session {
    /// Дата сеанса, `ГГГГ-ММ-ДД`.
    pub fn date(&self) -> &str {
        self.start.split(' ').next().unwrap_or("")
    }
}

/// Что не так со строкой файла.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErrorKind {
    /// Полей не четыре.
    Fields(usize),
    /// Начало не в виде `ГГГГ-ММ-ДД ЧЧ:ММ`.
    Start,
    /// Зал или длительность — не положительное число.
    Number(String),
}

/// Ошибка разбора с номером строки (с единицы).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub line: usize,
    pub kind: ErrorKind,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "строка {}: ", self.line)?;
        match &self.kind {
            ErrorKind::Fields(n) => write!(f, "ожидалось 4 поля через `;`, а их {n}"),
            ErrorKind::Start => write!(f, "начало сеанса должно быть вида 2026-12-19 19:30"),
            ErrorKind::Number(s) => write!(f, "`{s}` — не положительное число"),
        }
    }
}

impl std::error::Error for ParseError {}

/// Разбирает файл расписания.
pub fn parse_schedule(text: &str) -> Result<Vec<Session>, ParseError> {
    let mut sessions = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let error = |kind| ParseError { line: i + 1, kind };
        let fields: Vec<&str> = line.split(';').map(str::trim).collect();
        let [start, film, hall, minutes] = fields[..] else {
            return Err(error(ErrorKind::Fields(fields.len())));
        };
        if !looks_like_start(start) {
            return Err(error(ErrorKind::Start));
        }
        let number = |s: &str| match s.parse::<u32>() {
            Ok(n) if n > 0 => Ok(n),
            _ => Err(error(ErrorKind::Number(s.to_string()))),
        };
        sessions.push(Session {
            start: start.to_string(),
            film: film.to_string(),
            hall: number(hall)?,
            minutes: number(minutes)?,
        });
    }
    Ok(sessions)
}

fn looks_like_start(s: &str) -> bool {
    let pattern = b"dddd-dd-dd dd:dd";
    s.len() == pattern.len()
        && s.bytes().zip(pattern).all(|(b, &p)| if p == b'd' { b.is_ascii_digit() } else { b == p })
}
