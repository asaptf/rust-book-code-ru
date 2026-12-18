//! Афиша: строки расписания вида `18:30;Сталкер;зал 1`, разобранные без копирования.

/// Сеанс, поля которого указывают внутрь исходного текста.
///
/// `'a` — время жизни этого текста: сеанс не может пережить строку, из которой
/// он разобран.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session<'a> {
    pub time: &'a str,
    pub film: &'a str,
    pub hall: &'a str,
}

impl<'a> Session<'a> {
    /// Разбирает одну строку. Пустые поля и лишние `;` — `None`.
    pub fn parse(line: &'a str) -> Option<Session<'a>> {
        let mut parts = line.split(';').map(str::trim);
        let session = Session { time: parts.next()?, film: parts.next()?, hall: parts.next()? };
        let complete = !session.time.is_empty() && !session.film.is_empty();
        (complete && !session.hall.is_empty() && parts.next().is_none()).then_some(session)
    }

    /// Копия, которая владеет своими строками и не зависит от текста.
    pub fn to_owned_session(&self) -> OwnedSession {
        OwnedSession {
            time: self.time.to_string(),
            film: self.film.to_string(),
            hall: self.hall.to_string(),
        }
    }
}

/// Тот же сеанс, но со своими строками.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedSession {
    pub time: String,
    pub film: String,
    pub hall: String,
}

/// Все сеансы из текста; строки, которые не разобрались, пропускаются.
pub fn parse_schedule(text: &str) -> Vec<Session<'_>> {
    text.lines().filter_map(Session::parse).collect()
}

/// Самое длинное название фильма в расписании.
///
/// Результат живёт столько же, сколько текст, а не столько, сколько срез сеансов.
pub fn longest_title<'a>(sessions: &[Session<'a>]) -> Option<&'a str> {
    sessions.iter().map(|s| s.film).max_by_key(|film| film.chars().count())
}

/// Часы из строки «18:30». Время жизни выведено по правилам элизии.
pub fn hour(time: &str) -> &str {
    time.split_once(':').map_or(time, |(hour, _)| hour)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_skips_bad_lines() {
        let text = String::from("18:30;Андрей Рублёв;зал 1\nмусор\n21:00; Солярис ;зал 2\n;;\n");
        let sessions = parse_schedule(&text);
        assert_eq!(sessions.len(), 2);
        assert_eq!(sessions[1].film, "Солярис");
        assert_eq!(longest_title(&sessions), Some("Андрей Рублёв"));
        assert_eq!(hour(sessions[1].time), "21");
    }

    #[test]
    fn owned_session_outlives_text() {
        let owned = {
            let text = String::from("10:00;Зеркало;зал 3");
            parse_schedule(&text)[0].to_owned_session()
        };
        assert_eq!(owned.film, "Зеркало");
    }
}
