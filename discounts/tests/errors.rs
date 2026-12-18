//! Ошибки разбора называют строку, считая с единицы. Этот тест появился после
//! прогона `cargo mutants` (глава 26): ни одно свойство номер строки не проверяло.

use discounts::{ParseError, parse};

#[test]
fn errors_name_the_line_counting_from_one() {
    let error = parse("Попкорн;300;1\nКола;сто;1\n").unwrap_err();
    assert_eq!(error, ParseError::Number { line: 2 });
    assert_eq!(error.to_string(), "строка 2: цена и количество — числа");
}
