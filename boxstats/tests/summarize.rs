use boxstats::{FilmStat, summarize};

#[test]
fn counts_films_duplicates_and_bad_lines() {
    let log = "Солярис;1;5;45000;a\nСолярис;1;6;45000;b\n\nСталкер;2;1;50000;c\nСолярис;1;5;45000;a\nплохая строка\n";
    let report = summarize(log);
    assert_eq!(
        report.films,
        vec![
            FilmStat { film: "Солярис".into(), tickets: 2, revenue: 90_000 },
            FilmStat { film: "Сталкер".into(), tickets: 1, revenue: 50_000 },
        ]
    );
    assert_eq!(report.duplicates, 1);
    assert_eq!(report.bad_lines, vec![6]);
}

#[test]
fn empty_log() {
    assert_eq!(summarize(""), Default::default());
}
