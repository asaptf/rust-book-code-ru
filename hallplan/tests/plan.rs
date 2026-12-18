use hallplan::{AddError, Schedule, Session, SessionId};

fn s(hall: u32, start: u32, length: u32) -> Session {
    Session { hall, start, length }
}

#[test]
fn fifteen_minutes_for_cleaning_are_enough() {
    let mut plan = Schedule::new();
    plan.add(s(1, 600, 120)).unwrap();
    assert!(plan.add(s(1, 735, 90)).is_ok());
}

#[test]
fn fourteen_minutes_are_not() {
    let mut plan = Schedule::new();
    let first = plan.add(s(1, 600, 120)).unwrap();
    assert_eq!(plan.add(s(1, 734, 90)), Err(AddError::Overlap { with: first }));
}

#[test]
fn cleaning_is_needed_before_an_existing_session_too() {
    let mut plan = Schedule::new();
    let late = plan.add(s(1, 600, 120)).unwrap();
    assert_eq!(plan.add(s(1, 400, 190)), Err(AddError::Overlap { with: late }));
}

#[test]
fn other_halls_do_not_matter() {
    let mut plan = Schedule::new();
    plan.add(s(1, 600, 120)).unwrap();
    assert!(plan.add(s(2, 600, 120)).is_ok());
}

#[test]
fn empty_session_is_an_error() {
    let mut plan = Schedule::new();
    assert_eq!(plan.add(s(1, 600, 0)), Err(AddError::Empty));
}

#[test]
fn the_earliest_conflicting_session_is_reported() {
    let mut plan = Schedule::new();
    let _late = plan.add(s(1, 900, 100)).unwrap();
    let early = plan.add(s(1, 600, 100)).unwrap();
    assert_eq!(early, SessionId(1));
    assert_eq!(plan.add(s(1, 650, 300)), Err(AddError::Overlap { with: early }));
}
