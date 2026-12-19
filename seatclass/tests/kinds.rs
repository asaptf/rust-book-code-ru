use seatclass::{Counts, Price, SeatKind, Tariff, UnknownKind, count};

#[test]
fn prices() {
    let t = Tariff { standard: Price(40000) };
    assert_eq!(t.price(SeatKind::Standard), Price(40000));
    assert_eq!(t.price(SeatKind::Vip), Price(60000));
    assert_eq!(t.price(SeatKind::Wheelchair), Price(40000));
    assert_eq!(t.price(SeatKind::Sofa), Price(80000));
    assert_eq!("D".parse(), Ok(SeatKind::Sofa));
    assert_eq!(Price(60050).to_string(), "600,50 ₽");
}

#[test]
fn counts_row() {
    // Counts с 0.4.0 #[non_exhaustive]: литерал Counts { .. } здесь не компилируется,
    // тест читает поля, как читал бы их любой пользователь крейта.
    let c: Counts = count("SSVVWSDD").unwrap();
    assert_eq!((c.standard, c.vip, c.wheelchair, c.sofa), (3, 2, 1, 2));
    assert_eq!(count("SSX"), Err(UnknownKind('X')));
}

#[test]
fn unknown_kind_message_names_the_letter() {
    assert_eq!(UnknownKind('X').to_string(), "неизвестная категория места: 'X'");
}
