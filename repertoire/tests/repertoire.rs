use repertoire::{AddError, NewSession, Repertoire};

fn new(start: &str, hall: u32, minutes: u32) -> NewSession {
    NewSession { start: start.to_string(), film: "Дюна".to_string(), hall, minutes }
}

#[test]
fn cleaning_time_separates_sessions_in_one_hall() {
    let mut r = Repertoire::new();
    let first = r.add(new("2026-12-19 12:00", 1, 100)).unwrap();
    // 12:00 + 100 мин = 13:40, плюс уборка 15 мин: зал свободен с 13:55.
    assert_eq!(r.add(new("2026-12-19 13:54", 1, 60)), Err(AddError::Overlap { with: first.id }));
    assert!(r.add(new("2026-12-19 13:55", 1, 60)).is_ok());
    assert!(r.add(new("2026-12-19 13:00", 2, 60)).is_ok());
}

#[test]
fn sessions_across_midnight_still_clash() {
    let mut r = Repertoire::new();
    r.add(new("2026-12-31 23:00", 1, 120)).unwrap();
    assert!(matches!(r.add(new("2027-01-01 00:30", 1, 60)), Err(AddError::Overlap { .. })));
    assert_eq!(r.add(new("2026-02-29 10:00", 1, 60)), Err(AddError::BadStart));
}
