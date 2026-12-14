//! Карта пляжа. Пример к главе 3: человек пишет типы и тесты, агент — реализацию.
//!
//! Координаты краба приходят строкой вида `"3,-2"`: сначала `x`, потом `y`.

/// Позиция краба на песке.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i32,
    pub y: i32,
}

/// Что может пойти не так при разборе строки с координатами.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    /// Строка пустая или из одних пробелов.
    Empty,
    /// В строке нет запятой между `x` и `y`.
    MissingComma,
    /// Одна из частей не является числом `i32`. Внутри — эта часть без пробелов по краям.
    BadNumber(String),
}

/// Разбирает строку вида `"x,y"` в [`Position`].
///
/// Пробелы вокруг чисел допускаются: `" 3 , -2 "` — то же самое, что `"3,-2"`.
pub fn parse_position(s: &str) -> Result<Position, ParseError> {
    let input = s.trim();
    if input.is_empty() {
        return Err(ParseError::Empty);
    }

    let (x, y) = input.split_once(',').ok_or(ParseError::MissingComma)?;
    let x = x.trim();
    let y = y.trim();

    let x = x.parse::<i32>().map_err(|_| ParseError::BadNumber(x.to_owned()))?;
    let y = y.parse::<i32>().map_err(|_| ParseError::BadNumber(y.to_owned()))?;

    Ok(Position { x, y })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_plain_pair() {
        assert_eq!(parse_position("3,-2"), Ok(Position { x: 3, y: -2 }));
    }

    #[test]
    fn trims_spaces_around_numbers() {
        assert_eq!(parse_position(" 3 , -2 "), Ok(Position { x: 3, y: -2 }));
    }

    #[test]
    fn empty_string_is_an_error() {
        assert_eq!(parse_position(""), Err(ParseError::Empty));
        assert_eq!(parse_position("   "), Err(ParseError::Empty));
    }

    #[test]
    fn number_without_comma_is_an_error() {
        assert_eq!(parse_position("3"), Err(ParseError::MissingComma));
    }

    #[test]
    fn reports_the_part_that_is_not_a_number() {
        assert_eq!(parse_position("3,краб"), Err(ParseError::BadNumber("краб".into())));
    }

    #[test]
    fn extra_parts_belong_to_y_and_are_rejected() {
        // Делим по первой запятой: всё, что после неё, должно быть числом y.
        assert_eq!(parse_position("1,2,3"), Err(ParseError::BadNumber("2,3".into())));
    }

    #[test]
    fn overflow_is_an_error_not_a_panic() {
        assert_eq!(
            parse_position("99999999999,0"),
            Err(ParseError::BadNumber("99999999999".into()))
        );
    }
}
