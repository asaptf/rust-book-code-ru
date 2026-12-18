//! Кассовый чарт: какие фильмы собрали больше всего денег за день.
//!
//! Журнал продаж — текст, строка на проданный билет: `время;фильм;цена`, например
//! `18:20;Дюна;450`. Строки, в которых не ровно три поля, пустое название или цена не
//! число, пропускаются: журнал пишут несколько касс, и битая строка не должна ронять
//! отчёт. Название сравнивается после обрезки пробелов по краям.

use std::collections::HashMap;

/// Первые `n` фильмов по выручке, от большей к меньшей; при равной выручке — по
/// названию в порядке строк Rust (`str::cmp`). Выручка складывается с насыщением:
/// больше `u64::MAX` не бывает.
///
/// ```
/// let log = "18:20;Дюна;450\n18:25;Брат;300\n18:30; Дюна ;450\nмусор\n";
/// assert_eq!(topchart::top_films(log, 5), [("Дюна".to_string(), 900), ("Брат".to_string(), 300)]);
/// ```
pub fn top_films(log: &str, n: usize) -> Vec<(String, u64)> {
    // Ключи — срезы журнала: пока считаем, ни одной строки не копируем.
    let mut totals: HashMap<&str, u64> = HashMap::new();
    for line in log.lines() {
        let mut fields = line.split(';');
        let (Some(_), Some(film), Some(price), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            continue;
        };
        let film = film.trim();
        if film.is_empty() {
            continue;
        }
        let Ok(price) = price.trim().parse::<u64>() else {
            continue;
        };
        let total = totals.entry(film).or_insert(0);
        *total = total.saturating_add(price);
    }
    let mut top: Vec<(String, u64)> =
        totals.into_iter().map(|(film, total)| (film.to_string(), total)).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top.truncate(n);
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    fn top(log: &str, n: usize) -> Vec<(String, u64)> {
        top_films(log, n)
    }

    #[test]
    fn sums_by_film_and_sorts_by_revenue_then_name() {
        let log = "10:00;Брат;300\n10:05;Дюна;450\n10:10;Аватар;450\n10:15;Брат;300\n";
        assert_eq!(
            top(log, 10),
            [("Брат".into(), 600), ("Аватар".into(), 450), ("Дюна".into(), 450)]
        );
        assert_eq!(top(log, 1), [("Брат".into(), 600)]);
        assert_eq!(top(log, 0), []);
    }

    #[test]
    fn skips_broken_lines() {
        let log =
            "10:00;Брат\n10:00;Брат;300;лишнее\n10:00; ;300\n10:00;Брат;сто\n\n10:00;Брат;-5\n";
        assert_eq!(top(log, 10), []);
    }

    #[test]
    fn trims_names_and_prices_and_saturates() {
        let log = format!("1; Брат ; 300 \r\n2;Брат;{}\n", u64::MAX);
        assert_eq!(top(&log, 10), [("Брат".into(), u64::MAX)]);
    }

    /// `trim` обрезает любые пробельные символы Юникода, не только ASCII. Этот тест
    /// появился, когда покрытие уже было 100 % (глава 27).
    #[test]
    fn trims_unicode_spaces_too() {
        assert_eq!(top("1;\u{a0}Брат\u{2003};300\n2;Брат;300\n", 10), [("Брат".into(), 600)]);
    }
}
