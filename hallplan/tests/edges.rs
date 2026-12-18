//! Крайние случаи, которых нет в tests/plan.rs. Ими в главе 33 проверялись решения агентов.

use hallplan::{AddError, Schedule, Session, SessionId};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn s(hall: u32, start: u32, length: u32) -> Session {
    Session { hall, start, length }
}

fn overlap(r: Result<SessionId, AddError>) -> Option<SessionId> {
    match r {
        Err(AddError::Overlap { with }) => Some(with),
        _ => None,
    }
}

fn check(name: &str, fails: &mut Vec<String>, f: impl FnOnce() -> bool) {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(true) => {}
        Ok(false) => fails.push(format!("НЕВЕРНО: {name}")),
        Err(_) => fails.push(format!("ПАНИКА: {name}")),
    }
}

#[test]
fn edge_cases() {
    let mut fails = Vec::new();
    check(
        "перерыв 15 минут после сеанса допустим",
        &mut fails,
        || {
            let mut p = Schedule::new();
            p.add(s(1, 600, 120)).is_ok() && p.add(s(1, 735, 90)).is_ok()
        },
    );
    check(
        "перерыв 14 минут после сеанса — конфликт с ним",
        &mut fails,
        || {
            let mut p = Schedule::new();
            let a = p.add(s(1, 600, 120)).unwrap();
            overlap(p.add(s(1, 734, 90))) == Some(a)
        },
    );
    check(
        "перерыв 14 минут перед сеансом — конфликт",
        &mut fails,
        || {
            let mut p = Schedule::new();
            let a = p.add(s(1, 600, 120)).unwrap();
            overlap(p.add(s(1, 400, 186))) == Some(a)
        },
    );
    check(
        "перерыв 15 минут перед сеансом допустим",
        &mut fails,
        || {
            let mut p = Schedule::new();
            p.add(s(1, 600, 120)).unwrap();
            p.add(s(1, 400, 185)).is_ok()
        },
    );
    check(
        "сеанс вплотную (перерыв 0) — конфликт",
        &mut fails,
        || {
            let mut p = Schedule::new();
            let a = p.add(s(1, 600, 120)).unwrap();
            overlap(p.add(s(1, 720, 60))) == Some(a)
        },
    );
    check("другой зал не мешает", &mut fails, || {
        let mut p = Schedule::new();
        p.add(s(1, 600, 120)).unwrap();
        p.add(s(2, 600, 120)).is_ok()
    });
    check(
        "новый сеанс целиком накрывает старый",
        &mut fails,
        || {
            let mut p = Schedule::new();
            let a = p.add(s(1, 600, 60)).unwrap();
            overlap(p.add(s(1, 500, 300))) == Some(a)
        },
    );
    check("тот же интервал — конфликт", &mut fails, || {
        let mut p = Schedule::new();
        let a = p.add(s(1, 600, 60)).unwrap();
        overlap(p.add(s(1, 600, 60))) == Some(a)
    });
    check(
        "нулевая длина — ошибка и не добавлена",
        &mut fails,
        || {
            let mut p = Schedule::new();
            p.add(s(1, 600, 0)).is_err() && p.hall(1).is_empty()
        },
    );
    check(
        "из нескольких мешающих назван самый ранний",
        &mut fails,
        || {
            let mut p = Schedule::new();
            let _late = p.add(s(1, 900, 100)).unwrap();
            let early = p.add(s(1, 600, 100)).unwrap();
            overlap(p.add(s(1, 650, 300))) == Some(early)
        },
    );
    check(
        "самый ранний, даже если добавлен последним из трёх",
        &mut fails,
        || {
            let mut p = Schedule::new();
            p.add(s(1, 1000, 50)).unwrap();
            p.add(s(1, 800, 50)).unwrap();
            let first = p.add(s(1, 600, 50)).unwrap();
            overlap(p.add(s(1, 500, 600))) == Some(first)
        },
    );
    check(
        "отклонённый сеанс не попал в расписание",
        &mut fails,
        || {
            let mut p = Schedule::new();
            p.add(s(1, 600, 120)).unwrap();
            let _ = p.add(s(1, 700, 60));
            p.hall(1).len() == 1
        },
    );
    check(
        "конец недели: start + length > u32::MAX без паники",
        &mut fails,
        || {
            let mut p = Schedule::new();
            let _ = p.add(s(1, u32::MAX - 10, 100));
            let _ = p.add(s(1, u32::MAX - 200, 100));
            true
        },
    );
    check(
        "сеанс у верхней границы не конфликтует с ранним",
        &mut fails,
        || {
            let mut p = Schedule::new();
            p.add(s(1, 0, 100)).unwrap();
            p.add(s(1, u32::MAX - 200, 100)).is_ok()
        },
    );
    assert!(fails.is_empty(), "{fails:#?}");
}
