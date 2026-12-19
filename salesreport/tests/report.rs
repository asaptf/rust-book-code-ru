use salesreport::{Sale, When, WhenError, parse_when, to_json, total};

fn sale(film: &str, seats: u32, revenue_kopecks: u64) -> Sale {
    Sale { film: film.to_string(), seats, revenue_kopecks }
}

fn film_json(film: &str) -> String {
    to_json(&[sale(film, 1, 100)])
}

#[test]
fn total_sums_revenue() {
    assert_eq!(total(&[sale("Дюна", 120, 4_500_000), sale("Брат", 40, 1_200_000)]), 5_700_000);
}

#[test]
fn json_of_two_sales_and_of_none() {
    assert_eq!(to_json(&[]), "[]");
    assert_eq!(
        to_json(&[sale("Дюна", 120, 4_500_000), sale("Брат", 40, u64::MAX)]),
        r#"[{"film":"Дюна","seats":120,"revenue_kopecks":4500000},{"film":"Брат","seats":40,"revenue_kopecks":18446744073709551615}]"#
    );
}

#[test]
fn json_escapes_what_rfc_8259_requires() {
    assert_eq!(
        film_json(r#"Фильм "Х""#),
        r#"[{"film":"Фильм \"Х\"","seats":1,"revenue_kopecks":100}]"#
    );
    assert!(film_json(r"C:\кино").contains(r#""C:\\кино""#));
    assert!(film_json("a\nb\tc").contains(r#""a\nb\tc""#));
    assert!(film_json("звонок\u{7}\u{0}").contains(r#""звонок\u0007\u0000""#));
    assert!(film_json("Амели 🎬").contains(r#""Амели 🎬""#));
}

fn w(year: u16, month: u8, day: u8, hour: u8, minute: u8) -> When {
    When { year, month, day, hour, minute }
}

#[test]
fn parses_valid_dates() {
    assert_eq!(parse_when("2026-12-19 19:30"), Ok(w(2026, 12, 19, 19, 30)));
    assert_eq!(parse_when("2028-02-29 10:00"), Ok(w(2028, 2, 29, 10, 0)));
    assert_eq!(parse_when("2000-02-29 00:00"), Ok(w(2000, 2, 29, 0, 0)));
    assert_eq!(parse_when("2026-12-31 23:59"), Ok(w(2026, 12, 31, 23, 59)));
}

#[test]
fn impossible_dates_are_out_of_range() {
    for text in [
        "2026-02-29 10:00",
        "1900-02-29 10:00",
        "2026-04-31 10:00",
        "2026-04-00 10:00",
        "2026-00-10 10:00",
        "2026-13-01 10:00",
        "2026-12-31 24:00",
        "2026-12-31 10:60",
        "0000-01-01 10:00",
    ] {
        assert_eq!(parse_when(text), Err(WhenError::OutOfRange), "{text}");
    }
}

#[test]
fn wrong_shapes_are_format_errors() {
    for text in [
        "",
        "завтра вечером",
        "2026-1-5 9:05",
        " 2026-12-19 19:30",
        "2026-12-19T19:30",
        "2026-12-19 19:30:00",
        "+026-12-19 19:30",
        "٢٠٢٦-12-19 19:30",
    ] {
        assert_eq!(parse_when(text), Err(WhenError::Format), "{text}");
    }
}
