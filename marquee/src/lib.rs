//! Табло над кассой кинотеатра: названия фильмов и время сеансов.
//! Названия бывают русскими, и ширину табло считаем в символах, а не в байтах.

use std::borrow::Cow;

/// Сокращает название до `max` символов. Если название не помещается,
/// последним символом ставит многоточие `…`.
///
/// Короткое название возвращается как есть, без копирования:
/// `Cow::Borrowed` с тем же срезом. Новая строка создаётся, только если
/// название пришлось обрезать.
///
/// Символ здесь — `char`. Буква, записанная двумя символами (например, «é»
/// как «e» и отдельное ударение), может разорваться на месте среза.
pub fn shorten(title: &str, max: usize) -> Cow<'_, str> {
    if title.chars().count() <= max {
        return Cow::Borrowed(title);
    }
    if max == 0 {
        return Cow::Borrowed("");
    }
    // Байтовая позиция символа с номером `max - 1`: на ней режем.
    // Внутри символа резать нельзя, поэтому позицию спрашиваем у `char_indices`.
    match title.char_indices().nth(max - 1) {
        Some((end, _)) => Cow::Owned(format!("{}…", &title[..end])),
        None => Cow::Borrowed(title),
    }
}

/// Строка табло ровно на `width` символов: название слева, время справа.
pub fn board_line(title: &str, time: &str, width: usize) -> String {
    let room = width.saturating_sub(time.chars().count() + 1);
    let title = shorten(title, room);
    format!("{title:<room$} {time}")
}

/// Названия, в которых встречается `query`, без учёта регистра.
/// Возвращает ссылки на исходные названия, сами названия не копирует.
pub fn find_titles<'a>(titles: &[&'a str], query: &str) -> Vec<&'a str> {
    let query = query.to_lowercase();
    titles.iter().filter(|title| title.to_lowercase().contains(&query)).copied().collect()
}

/// Первое слово названия: срез исходной строки до первого пробела.
pub fn first_word(title: &str) -> &str {
    match title.find(' ') {
        Some(end) => &title[..end],
        None => title,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_title_is_borrowed() {
        let title = "Сталкер";
        assert!(matches!(shorten(title, 10), Cow::Borrowed("Сталкер")));
    }

    #[test]
    fn long_title_is_cut_by_chars() {
        assert_eq!(shorten("Москва слезам не верит", 10), "Москва сл…");
        assert_eq!(shorten("Apocalypse Now", 10), "Apocalyps…");
    }

    #[test]
    fn zero_width() {
        assert_eq!(shorten("Сталкер", 0), "");
    }

    #[test]
    fn board_line_has_exact_width() {
        for title in ["Сталкер", "Москва слезам не верит", "Heat"] {
            let line = board_line(title, "13:30", 22);
            assert_eq!(line.chars().count(), 22, "{line}");
        }
    }

    #[test]
    fn find_ignores_case() {
        let titles = ["Сталкер", "Москва слезам не верит", "Брат"];
        assert_eq!(find_titles(&titles, "МОСКВА"), ["Москва слезам не верит"]);
        assert!(find_titles(&titles, "титаник").is_empty());
    }

    #[test]
    fn first_word_is_a_slice() {
        assert_eq!(first_word("Москва слезам не верит"), "Москва");
        assert_eq!(first_word("Сталкер"), "Сталкер");
    }
}
