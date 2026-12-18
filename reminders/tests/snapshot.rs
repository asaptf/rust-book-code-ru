//! Отчёт целиком — снимком.

use reminders::{Booking, Clock, Minutes, Sms, SmsError, remind};

struct At(Minutes);

impl Clock for At {
    fn now(&self) -> Minutes {
        self.0
    }
}

/// Шлюз, у которого второй номер неверный, а на четвёртом он падает.
struct Flaky;

impl Sms for Flaky {
    fn send(&self, phone: &str, _text: &str) -> Result<(), SmsError> {
        match phone {
            "+70000000002" => Err(SmsError::BadNumber),
            "+70000000004" => Err(SmsError::Unavailable),
            _ => Ok(()),
        }
    }
}

#[test]
fn report_of_a_bad_evening() {
    let mut bookings: Vec<Booking> = (1..=5)
        .map(|n| Booking {
            phone: format!("+7000000000{n}"),
            film: "Дюна".to_string(),
            starts_at: 1100,
            reminded: false,
        })
        .collect();
    let report = remind(&mut bookings, &At(1080), &Flaky);
    insta::assert_snapshot!(report.to_string());
}
