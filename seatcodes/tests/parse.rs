use seatcodes::{Seat, parse};

#[test]
fn parses_code() {
    assert_eq!(parse("A12"), Ok(Seat { row: 'A', number: 12 }));
}

#[test]
fn rejects_zero() {
    assert_eq!(parse("B0"), Err(seatcodes::SeatError::BadNumber("B0".into())));
}

#[test]
fn lowercase_row() {
    assert_eq!(parse("c7"), Ok(Seat { row: 'C', number: 7 }));
}

#[test]
fn range_in_one_row() {
    let seats = seatcodes::parse_range("A3-A5").unwrap();
    assert_eq!(seats.iter().map(|s| s.number).collect::<Vec<_>>(), vec![3, 4, 5]);
}

#[test]
fn old_option_api_through_ok() {
    // Миграция с 0.1: прежний Option получается из Result одним вызовом.
    assert_eq!(parse("A0").ok(), None);
    assert!(parse("A1").ok().is_some());
}

#[test]
fn error_names_the_code() {
    let err = parse("12").unwrap_err();
    assert_eq!(err.to_string(), "в коде места «12» нет буквы ряда");
}
