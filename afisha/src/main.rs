//! afisha: расписание на сегодня, самый длинный фильм, сеансы по часам.

use afisha::{OwnedSession, hour, longest_title, parse_schedule};

const SCHEDULE: &str = "\
10:00;Зеркало;зал 3
12:30;Иваново детство;зал 1
15:00;Сталкер;зал 1
сломанная строка
18:30;Солярис;зал 2
21:00;Андрей Рублёв;зал 1
";

fn main() {
    let sessions = parse_schedule(SCHEDULE);
    for s in &sessions {
        println!("{:>5}  {:<18}{}", s.time, s.film, s.hall);
    }
    if let Some(title) = longest_title(&sessions) {
        println!("\nсамое длинное название: {title}");
    }

    let evening: Vec<OwnedSession> = sessions
        .iter()
        .filter(|s| hour(s.time).parse::<u8>().is_ok_and(|h| h >= 18))
        .map(|s| s.to_owned_session())
        .collect();
    println!("вечерних сеансов: {}", evening.len());
}
