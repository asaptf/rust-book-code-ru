use hallplan::{Schedule, Session};

#[test]
fn sessions_of_a_hall_are_sorted() {
    let mut plan = Schedule::new();
    plan.add(Session { hall: 1, start: 600, length: 120 }).unwrap();
    plan.add(Session { hall: 1, start: 100, length: 120 }).unwrap();
    plan.add(Session { hall: 2, start: 0, length: 90 }).unwrap();
    let starts: Vec<u32> = plan.hall(1).iter().map(|s| s.start).collect();
    assert_eq!(starts, [100, 600]);
}
