//! Напоминания о сеансе по SMS. Время и шлюз спрятаны за трейтами, чтобы в тестах
//! их можно было подменить.

use std::fmt;

/// Минуты от полуночи.
pub type Minutes = u32;

/// Источник текущего времени.
pub trait Clock {
    fn now(&self) -> Minutes;
}

/// SMS-шлюз. Текст длиннее [`SMS_LIMIT`] символов шлюз отправляет несколькими
/// сообщениями, и каждое оплачивается отдельно, поэтому длиннее мы не пишем.
pub trait Sms {
    fn send(&self, phone: &str, text: &str) -> Result<(), SmsError>;
}

/// Почему шлюз не отправил сообщение.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SmsError {
    /// Номер не существует; повторять бессмысленно.
    BadNumber,
    /// Шлюз недоступен; остальным в этот раз тоже не отправить.
    Unavailable,
}

/// Бронь, о которой может понадобиться напомнить.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Booking {
    pub phone: String,
    pub film: String,
    pub starts_at: Minutes,
    pub reminded: bool,
}

/// Символов в одном SMS на кириллице.
pub const SMS_LIMIT: usize = 70;

/// За сколько минут до начала напоминаем.
pub const AHEAD: Minutes = 60;

/// Итог одного прохода.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub sent: Vec<String>,
    pub bad_numbers: Vec<String>,
    /// Не отправлены, потому что шлюз недоступен; попробуем в следующий проход.
    pub postponed: Vec<String>,
}

/// Текст напоминания, не длиннее [`SMS_LIMIT`] символов: длинное название фильма
/// обрезается с многоточием.
pub fn message(booking: &Booking) -> String {
    let (hours, minutes) = (booking.starts_at / 60, booking.starts_at % 60);
    let text = |film: &str| format!("«{film}» начнётся в {hours:02}:{minutes:02}. Ждём вас!");
    let full = text(&booking.film);
    let extra = full.chars().count().saturating_sub(SMS_LIMIT);
    if extra == 0 {
        return full;
    }
    let keep = booking.film.chars().count().saturating_sub(extra + 1);
    let short: String = booking.film.chars().take(keep).chain(['…']).collect();
    text(&short)
}

/// Отправляет напоминания о сеансах, которые начнутся в ближайший час, тем, кому
/// ещё не напоминали. Успешно уведомлённые брони помечаются `reminded`.
///
/// Неверный номер не мешает остальным. Если шлюз недоступен, оставшиеся напоминания
/// откладываются до следующего прохода, без новых попыток отправки.
pub fn remind(bookings: &mut [Booking], clock: &impl Clock, sms: &impl Sms) -> Report {
    let now = clock.now();
    let mut report = Report::default();
    let mut gateway_down = false;
    for booking in bookings.iter_mut() {
        let due = booking.starts_at > now && booking.starts_at - now <= AHEAD;
        if booking.reminded || !due {
            continue;
        }
        if gateway_down {
            report.postponed.push(booking.phone.clone());
            continue;
        }
        match sms.send(&booking.phone, &message(booking)) {
            Ok(()) => {
                booking.reminded = true;
                report.sent.push(booking.phone.clone());
            }
            Err(SmsError::BadNumber) => report.bad_numbers.push(booking.phone.clone()),
            Err(SmsError::Unavailable) => {
                gateway_down = true;
                report.postponed.push(booking.phone.clone());
            }
        }
    }
    report
}

impl fmt::Display for Report {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "отправлено: {}", self.sent.len())?;
        for phone in &self.sent {
            writeln!(f, "  {phone}")?;
        }
        writeln!(f, "неверные номера: {}", self.bad_numbers.len())?;
        for phone in &self.bad_numbers {
            writeln!(f, "  {phone}")?;
        }
        write!(f, "отложено: {}", self.postponed.len())?;
        for phone in &self.postponed {
            write!(f, "\n  {phone}")?;
        }
        Ok(())
    }
}
