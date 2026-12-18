use pricelist::{ImportError, LineError, Price, import, parse_kopecks, total};

#[test]
fn kopecks_without_floats() {
    // На этих ценах `(рубли * 100.0) as u64` теряет копейку.
    for (text, kopecks) in [("0,29", 29), ("1,15", 115), ("4.35", 435), ("350,5", 35_050)] {
        assert_eq!(parse_kopecks(text), Ok(kopecks), "{text}");
    }
}

#[test]
fn every_kind_of_bad_price_is_an_error() {
    for text in ["350,555", "-5", "+350", "", "350,", ",50", "1,2,3", "3 50", "abc"] {
        assert_eq!(parse_kopecks(text), Err(LineError::BadPrice), "{text:?}");
    }
    assert_eq!(parse_kopecks("18446744073709551616"), Err(LineError::TooBig));
    assert_eq!(parse_kopecks("184467440737095516,16"), Err(LineError::TooBig));
    assert_eq!(parse_kopecks("184467440737095516,15"), Ok(u64::MAX));
}

#[test]
fn import_reports_every_bad_line() {
    let text = "Дюна;350,50\nБрат\n;300\nХит;1;2\nМульт;0,05";
    let errors = import(text).unwrap_err();
    let lines: Vec<_> = errors.iter().map(|e| (e.line, e.error)).collect();
    assert_eq!(lines, [(2, LineError::Shape), (3, LineError::NoFilm), (4, LineError::Shape)]);
    assert_eq!(errors[0].to_string(), "строка 2: ожидалась строка «фильм;цена»");
}

#[test]
fn import_and_total() {
    let prices = import("  Дюна ; 350,50 \nБрат;300\n").unwrap();
    assert_eq!(prices[0], Price { film: "Дюна".to_string(), kopecks: 35_050 });
    assert_eq!(total(&prices), Some(65_050));
}

#[test]
fn total_does_not_wrap() {
    let big = Price { film: "Хит".to_string(), kopecks: u64::MAX };
    assert_eq!(total(&[big.clone(), big]), None);
}

#[test]
fn error_line_numbers_count_blank_lines() {
    assert_eq!(import("\n\nБрат").unwrap_err(), [ImportError { line: 3, error: LineError::Shape }]);
}
