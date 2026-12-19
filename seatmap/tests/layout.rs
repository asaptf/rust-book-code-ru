use seatmap::{Cell, parse};

const HALL: &str = "\
..x. ....
.... ..x.
xx.. ....
";

#[test]
fn parse_and_query() {
    let mut hall = parse(HALL).unwrap();
    assert_eq!(hall.free_count(), 20);
    assert_eq!(hall.cell("1-3"), Some(Cell::Taken));
    assert_eq!(hall.cell("2-5"), Some(Cell::Free));
    assert_eq!(hall.cell("2-9"), None);
    assert_eq!(hall.take("2-5"), Ok(true));
    assert_eq!(hall.take("2-5"), Ok(false));
    assert_eq!(hall.render().lines().nth(1), Some(".... x.x."));
}

#[test]
fn best_seat() {
    let hall = parse(HALL).unwrap();
    assert_eq!(hall.best_free().as_deref(), Some("2-4"));
}

#[test]
fn errors() {
    assert_eq!(parse("").unwrap_err().to_string(), "пустая схема");
    assert_eq!(
        parse("..\n.o.").unwrap_err().to_string(),
        "ряд 2: неизвестный символ 'o' в позиции 2"
    );
}
