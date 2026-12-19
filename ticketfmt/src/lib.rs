//! Билеты кинотеатра: разбор строк кассы, форматирование цен, пути к чекам.

use std::path::{Path, PathBuf};

/// Билет.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    /// Фильм.
    pub film: String,
    /// Ряд, с 1.
    pub row: u32,
    /// Место, с 1.
    pub seat: u32,
    /// Цена в копейках.
    pub price: u64,
}

/// Цена в копейках → строка для чека.
///
/// ```
/// assert_eq!(ticketfmt::format_price(45050), "450,50 ₽");
/// assert_eq!(ticketfmt::format_price(700), "7,00 ₽");
/// ```
pub fn format_price(kopecks: u64) -> String {
    format!("{},{:02} ₽", kopecks / 100, kopecks % 100)
}

/// Разбирает строку кассы «фильм;ряд;место;цена». `None` — строка испорчена.
pub fn parse_line(line: &str) -> Option<Ticket> {
    let mut fields = line.split(';').map(str::trim);
    let film = fields.next()?.to_string();
    let row = fields.next()?.parse().ok()?;
    let seat = fields.next()?.parse().ok()?;
    let price = fields.next()?.parse().ok()?;
    // Пустое поле после последней `;` допустимо: касса иногда ставит её в конце строки.
    // Цепочка `if let … && …` удобнее, но она появилась в Rust 1.88, а rust-version — 1.85.
    if fields.next().is_some_and(|extra| !extra.is_empty()) {
        return None;
    }
    if film.is_empty() || row == 0 || seat == 0 {
        return None;
    }
    Some(Ticket { film, row, seat, price })
}

/// Строка билета для печати.
pub fn render(ticket: &Ticket) -> String {
    format!(
        "{} · ряд {} место {} · {}",
        ticket.film,
        ticket.row,
        ticket.seat,
        format_price(ticket.price)
    )
}

/// Имя файла чека по номеру продажи. В Windows двоеточие в имени файла запрещено,
/// поэтому там номер вида `2026-12-19:17` записывается через дефис.
///
/// Ветка для Windows выбрана через `cfg!(windows)`, а не `#[cfg(windows)]`: так обе ветки
/// компилируются и тестируются на любой ОС (глава 45).
fn receipt_file_name(sale_id: &str, windows: bool) -> String {
    if windows { format!("{}.txt", sale_id.replace(':', "-")) } else { format!("{sale_id}.txt") }
}

/// Путь к файлу чека: каталог и номер продажи.
pub fn receipt_path(dir: &Path, sale_id: &str) -> PathBuf {
    dir.join(receipt_file_name(sale_id, cfg!(windows)))
}

/// Выгрузка в CSV для бухгалтерии.
#[cfg(feature = "csv")]
pub mod csv {
    use super::Ticket;

    /// Строка CSV: фильм в кавычках, кавычки внутри удваиваются; цена в рублях с точкой.
    pub fn to_csv(ticket: &Ticket) -> String {
        format!(
            "\"{}\",{},{},{}.{:02}",
            ticket.film.replace('"', "\"\""),
            ticket.row,
            ticket.seat,
            ticket.price / 100,
            ticket.price % 100
        )
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn quotes_are_doubled() {
            let t = Ticket {
                film: "Он сказал \"нет\"".into(), row: 3, seat: 7, price: 45050
            };
            assert_eq!(to_csv(&t), "\"Он сказал \"\"нет\"\"\",3,7,450.50");
        }

        #[test]
        fn whole_rubles() {
            let t = Ticket { film: "Сталкер".into(), row: 1, seat: 1, price: 700 };
            assert_eq!(to_csv(&t), "\"Сталкер\",1,1,7.00");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn receipt_file_name_for_both_systems() {
        assert_eq!(receipt_file_name("2026-12-19:17", true), "2026-12-19-17.txt");
        assert_eq!(receipt_file_name("2026-12-19:17", false), "2026-12-19:17.txt");
    }

    #[test]
    fn receipt_path_keeps_directory() {
        let path = receipt_path(Path::new("receipts"), "2026-12-19:17");
        assert!(path.starts_with("receipts"));
        assert!(path.to_string_lossy().ends_with(".txt"));
    }
}
