use weekplan::{DAY, EditError, Schedule, Session, SessionId};

fn s(hall: u32, start: u32, length: u32) -> Session {
    Session { hall, start, length }
}

fn starts(plan: &Schedule, hall: u32) -> Vec<u32> {
    plan.hall(hall).iter().map(|s| s.start).collect()
}

#[test]
fn cancel_removes_the_session_and_returns_it() {
    let mut plan = Schedule::new();
    let keep = plan.add(s(1, 300, 90)).unwrap();
    let gone = plan.add(s(1, 600, 120)).unwrap();
    assert_eq!(plan.cancel(gone), Ok(s(1, 600, 120)));
    assert_eq!(starts(&plan, 1), [300]);
    assert_eq!(plan.cancel(gone), Err(EditError::NoSuchSession(gone)));
    assert!(plan.cancel(keep).is_ok());
}

#[test]
fn shift_moves_a_session_and_ignores_itself() {
    let mut plan = Schedule::new();
    let id = plan.add(s(1, 600, 120)).unwrap();
    // Сдвиг на 5 минут: старое и новое место пересекаются, но это один сеанс.
    plan.shift(id, 5).unwrap();
    plan.shift(id, -100).unwrap();
    assert_eq!(starts(&plan, 1), [505]);
}

#[test]
fn shift_before_the_start_of_the_week_is_an_error() {
    let mut plan = Schedule::new();
    let id = plan.add(s(1, 600, 120)).unwrap();
    assert_eq!(plan.shift(id, -700), Err(EditError::OutOfRange));
    assert_eq!(starts(&plan, 1), [600]);
}

#[test]
fn shift_past_the_end_of_the_week_is_an_error() {
    let mut plan = Schedule::new();
    let id = plan.add(s(1, 6 * DAY + 600, 120)).unwrap();
    assert_eq!(plan.shift(id, i32::try_from(DAY).unwrap()), Err(EditError::OutOfRange));
    assert_eq!(plan.add(s(1, 7 * DAY, 60)), Err(EditError::OutOfRange));
}

#[test]
fn fourteen_minutes_are_not_enough_for_cleaning() {
    // Точная проверка из `hallplan`, которую PR ослабил до `is_err()`.
    let mut plan = Schedule::new();
    let first = plan.add(s(1, 600, 120)).unwrap();
    assert_eq!(plan.add(s(1, 734, 90)), Err(EditError::Overlap { with: first }));
}

#[test]
fn shift_into_another_session_is_refused_and_changes_nothing() {
    let mut plan = Schedule::new();
    let first = plan.add(s(1, 600, 120)).unwrap();
    let second = plan.add(s(1, 900, 90)).unwrap();
    assert_eq!(plan.shift(second, -170), Err(EditError::Overlap { with: first }));
    assert_eq!(starts(&plan, 1), [600, 900]);
}

#[test]
fn shift_of_a_missing_session_is_an_error() {
    let mut plan = Schedule::new();
    assert_eq!(plan.shift(SessionId(42), 10), Err(EditError::NoSuchSession(SessionId(42))));
}

#[test]
fn copy_day_copies_every_session_of_the_day() {
    let mut plan = Schedule::new();
    plan.add(s(1, 600, 120)).unwrap();
    plan.add(s(2, 900, 90)).unwrap();
    plan.add(s(1, DAY + 300, 60)).unwrap();
    let copies = plan.copy_day(0, 2).unwrap();
    assert_eq!(copies.len(), 2);
    assert_eq!(starts(&plan, 1), [600, DAY + 300, 2 * DAY + 600]);
    assert_eq!(starts(&plan, 2), [900, 2 * DAY + 900]);
    assert_eq!(plan.minutes_booked(1), 120 + 60 + 120);
}

#[test]
fn copy_onto_a_busy_day_adds_nothing() {
    let mut plan = Schedule::new();
    plan.add(s(1, 600, 120)).unwrap();
    plan.add(s(2, 900, 90)).unwrap();
    let busy = plan.add(s(2, DAY + 950, 90)).unwrap();
    assert_eq!(plan.copy_day(0, 1), Err(EditError::Overlap { with: busy }));
    // Копия зала 1 конфликта не имела, но и она не добавлена.
    assert_eq!(starts(&plan, 1), [600]);
}

#[test]
fn copy_onto_itself_and_outside_the_week_are_errors() {
    let mut plan = Schedule::new();
    let id = plan.add(s(1, 600, 120)).unwrap();
    assert_eq!(plan.copy_day(0, 0), Err(EditError::Overlap { with: id }));
    assert_eq!(plan.copy_day(0, 7), Err(EditError::OutOfRange));
    assert_eq!(starts(&plan, 1), [600]);
}
