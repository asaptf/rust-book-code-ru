use ticketfmt::{Ticket, parse_line, render};

#[test]
fn parses_good_line() {
    let t = parse_line("Солярис; 3; 7; 45050").unwrap();
    assert_eq!(t, Ticket { film: "Солярис".into(), row: 3, seat: 7, price: 45050 });
    assert_eq!(render(&t), "Солярис · ряд 3 место 7 · 450,50 ₽");
}

#[test]
fn rejects_bad_lines() {
    for line in [
        "",
        "Солярис;3;7",
        "Солярис;0;7;100",
        ";3;7;100",
        "Солярис;3;7;100;лишнее",
        "Солярис;3;x;100",
    ] {
        assert_eq!(parse_line(line), None, "{line:?}");
    }
}

#[test]
fn trailing_semicolon_is_allowed() {
    assert!(parse_line("Солярис;3;7;45050;").is_some());
}
