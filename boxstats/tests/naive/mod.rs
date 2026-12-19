//! Исходная версия `summarize`, до ускорения. В библиотеку не входит: её подключают
//! тест на совпадение и пример с замерами.

use boxstats::{FilmStat, Report};

/// Исходная медленная версия: квадратичный поиск ключей и копия каждой строки и поля.
/// Оставлена как эталон: с ней сравнивает `tests/same_as_naive.rs`, её замеряет
/// `examples/timing.rs`.
pub fn summarize(log: &str) -> Report {
    let lines: Vec<String> = log.lines().map(|l| l.to_string()).collect();
    let mut films: Vec<FilmStat> = Vec::new();
    let mut seen_keys: Vec<String> = Vec::new();
    let mut report = Report::default();

    for (i, line) in lines.iter().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let parts: Vec<String> = line.split(';').map(|s| s.trim().to_string()).collect();
        if parts.len() != 5 {
            report.bad_lines.push(i + 1);
            continue;
        }
        let film = parts[0].clone();
        let session = parts[1].parse::<u32>();
        let seat = parts[2].parse::<u32>();
        let price = parts[3].parse::<i64>();
        let key = parts[4].clone();
        if film.is_empty() || key.is_empty() || session.is_err() || seat.is_err() {
            report.bad_lines.push(i + 1);
            continue;
        }
        let price = match price {
            Ok(p) if p >= 0 => p,
            _ => {
                report.bad_lines.push(i + 1);
                continue;
            }
        };
        if seen_keys.contains(&key) {
            report.duplicates += 1;
            continue;
        }
        seen_keys.push(key.clone());

        match films.iter().position(|f| f.film == film) {
            Some(idx) => {
                films[idx].tickets += 1;
                films[idx].revenue += price;
            }
            None => films.push(FilmStat { film: film.clone(), tickets: 1, revenue: price }),
        }
    }

    films.sort_by(|a, b| {
        b.revenue
            .cmp(&a.revenue)
            .then(b.tickets.cmp(&a.tickets))
            .then(a.film.clone().cmp(&b.film.clone()))
    });
    report.films = films;
    report
}
