//! Отчёт о продажах кинотеатра: выгрузка в JSON и разбор даты сеанса.
//!
//! Обе задачи решаются крейтами (`serde_json`, `chrono`, `jiff`, `time`), но
//! здесь написаны на стандартной библиотеке. Формат JSON нам нужен один и
//! фиксированный, а дата — одна строка без часовых поясов. Около сотни строк
//! своего кода против четырнадцати сторонних крейтов, восьми мест, где чужой код
//! выполняется при сборке, и одного крейта, который RustSec пометил как
//! заброшенный.

use std::fmt::Write as _;

/// Продажи одного фильма за день.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale {
    pub film: String,
    pub seats: u32,
    pub revenue_kopecks: u64,
}

/// Выручка за день, в копейках.
pub fn total(sales: &[Sale]) -> u64 {
    sales.iter().map(|s| s.revenue_kopecks).sum()
}

/// Выгрузка продаж в JSON для бухгалтерии: массив объектов с полями
/// `film`, `seats`, `revenue_kopecks`, без пробелов между элементами.
///
/// ```
/// use salesreport::{Sale, to_json};
///
/// let dune = Sale { film: "Дюна".to_string(), seats: 120, revenue_kopecks: 4_500_000 };
/// assert_eq!(to_json(&[dune]), r#"[{"film":"Дюна","seats":120,"revenue_kopecks":4500000}]"#);
/// ```
pub fn to_json(sales: &[Sale]) -> String {
    let mut json = String::from("[");
    for (i, sale) in sales.iter().enumerate() {
        if i > 0 {
            json.push(',');
        }
        json.push_str(r#"{"film":"#);
        push_json_string(&mut json, &sale.film);
        // Запись в `String` не возвращает ошибок: `fmt::Error` здесь невозможен.
        let _ =
            write!(json, r#","seats":{},"revenue_kopecks":{}}}"#, sale.seats, sale.revenue_kopecks);
    }
    json.push(']');
    json
}

/// Строка JSON в кавычках. Экранировать обязательно только кавычку, обратную
/// косую черту и управляющие символы U+0000–U+001F (RFC 8259, раздел 7);
/// остальной Юникод можно писать как есть.
fn push_json_string(json: &mut String, text: &str) {
    json.push('"');
    for ch in text.chars() {
        match ch {
            '"' => json.push_str(r#"\""#),
            '\\' => json.push_str(r"\\"),
            '\n' => json.push_str(r"\n"),
            '\r' => json.push_str(r"\r"),
            '\t' => json.push_str(r"\t"),
            '\u{0}'..='\u{1f}' => {
                let _ = write!(json, r"\u{:04x}", u32::from(ch));
            }
            _ => json.push(ch),
        }
    }
    json.push('"');
}

/// Дата и время сеанса.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct When {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
}

/// Почему не удалось разобрать дату сеанса.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhenError {
    /// Строка не похожа на `ГГГГ-ММ-ДД ЧЧ:ММ`.
    Format,
    /// Формат верный, но такой даты или времени не бывает.
    OutOfRange,
}

/// Разбирает дату сеанса вида `2026-12-19 19:30`: ровно такая длина, ASCII-цифры,
/// год с 0001 по 9999 по григорианскому календарю.
///
/// ```
/// use salesreport::{WhenError, parse_when};
///
/// assert!(parse_when("2028-02-29 19:30").is_ok());
/// assert_eq!(parse_when("2026-02-29 19:30"), Err(WhenError::OutOfRange));
/// assert_eq!(parse_when("2026-2-9 19:30"), Err(WhenError::Format));
/// ```
pub fn parse_when(text: &str) -> Result<When, WhenError> {
    const PATTERN: &[u8; 16] = b"dddd-dd-dd dd:dd";
    let bytes = text.as_bytes();
    let shape_ok = bytes.len() == PATTERN.len()
        && bytes.iter().zip(PATTERN).all(|(&b, &p)| match p {
            b'd' => b.is_ascii_digit(),
            _ => b == p,
        });
    if !shape_ok {
        return Err(WhenError::Format);
    }
    // Форма проверена: дальше только ASCII-цифры на известных местах. Число
    // собираем сами, а не через `str::parse`, которое приняло бы и `+12`.
    let number = |from: usize, to: usize| {
        bytes[from..to].iter().fold(0u16, |n, &b| n * 10 + u16::from(b - b'0'))
    };
    let year = number(0, 4);
    let [month, day, hour, minute] = [number(5, 7), number(8, 10), number(11, 13), number(14, 16)]
        .map(|n| {
            // Две цифры — не больше 99, в `u8` помещается всегда.
            u8::try_from(n).unwrap_or(u8::MAX)
        });
    let in_range =
        year >= 1 && (1..=days_in_month(year, month)).contains(&day) && hour <= 23 && minute <= 59;
    if !in_range {
        return Err(WhenError::OutOfRange);
    }
    Ok(When { year, month, day, hour, minute })
}

/// Дней в месяце; 0 для несуществующего месяца.
fn days_in_month(year: u16, month: u8) -> u8 {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    }
}
