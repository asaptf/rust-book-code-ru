#![no_main]

use libfuzzer_sys::fuzz_target;
use seatspec::{MAX_NUMBER, MAX_SEATS, parse};

fuzz_target!(|spec: &str| {
    // Падать нельзя ни на каком входе; а если список разобран, он должен
    // соблюдать обещания документации.
    if let Ok(seats) = parse(spec) {
        assert!(!seats.is_empty() && seats.len() <= MAX_SEATS);
        assert!(seats.iter().all(|s| (1..=MAX_NUMBER).contains(&s.number)));
    }
});
