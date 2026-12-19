//! Сводка продаж кассы за день (глава 41).
//!
//! Журнал — текст, по строке на продажу: `фильм;сеанс;место;цена;ключ`.

use std::collections::{HashMap, HashSet};

/// Итог по фильму.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilmStat {
    pub film: String,
    pub tickets: u32,
    /// Выручка в копейках.
    pub revenue: i64,
}

/// Сводка за день.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Report {
    /// По убыванию выручки, при равенстве — по убыванию билетов, потом по имени.
    pub films: Vec<FilmStat>,
    /// Сколько строк пропущено как повтор уже учтённого ключа.
    pub duplicates: u32,
    /// Номера испорченных строк, с единицы.
    pub bad_lines: Vec<usize>,
}

/// Считает сводку по журналу продаж.
///
/// Пустые строки пропускаются. Строка испорчена, если в ней не пять полей, сеанс или место
/// не число, цена не целое неотрицательное число копеек или пусто имя фильма или ключ.
/// Поля обрезаются от пробелов. Если ключ уже встречался в правильной строке, строка
/// считается повтором и не учитывается: засчитывается первая.
pub fn summarize(log: &str) -> Report {
    let mut films: Vec<FilmStat> = Vec::new();
    // Имя фильма → индекс в `films`; ключи и имена — срезы `log`, без копий.
    let mut film_index: HashMap<&str, usize> = HashMap::new();
    let mut seen_keys: HashSet<&str> = HashSet::new();
    let mut report = Report::default();

    for (i, line) in log.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let Some(sale) = parse_line(line) else {
            report.bad_lines.push(i + 1);
            continue;
        };
        if !seen_keys.insert(sale.key) {
            report.duplicates += 1;
            continue;
        }
        let idx = *film_index.entry(sale.film).or_insert_with(|| {
            films.push(FilmStat { film: sale.film.to_string(), tickets: 0, revenue: 0 });
            films.len() - 1
        });
        films[idx].tickets += 1;
        films[idx].revenue += sale.price;
    }

    films.sort_unstable_by(|a, b| {
        b.revenue.cmp(&a.revenue).then(b.tickets.cmp(&a.tickets)).then_with(|| a.film.cmp(&b.film))
    });
    report.films = films;
    report
}

/// Правильная строка журнала; поля — срезы исходной строки.
struct Sale<'a> {
    film: &'a str,
    price: i64,
    key: &'a str,
}

fn parse_line(line: &str) -> Option<Sale<'_>> {
    let mut fields = line.split(';').map(str::trim);
    let film = fields.next()?;
    let session = fields.next()?;
    let seat = fields.next()?;
    let price = fields.next()?;
    let key = fields.next()?;
    if fields.next().is_some() || film.is_empty() || key.is_empty() {
        return None;
    }
    session.parse::<u32>().ok()?;
    seat.parse::<u32>().ok()?;
    let price = price.parse::<i64>().ok().filter(|p| *p >= 0)?;
    Some(Sale { film, price, key })
}
