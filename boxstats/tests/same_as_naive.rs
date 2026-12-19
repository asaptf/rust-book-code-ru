//! Новая версия обязана совпадать со старой на любых журналах, в том числе испорченных.

mod naive;

use boxstats::summarize;
use naive::summarize as summarize_naive;

const TRICKY: &[&str] = &[
    "Солярис;+1;+5;+45000;a\n",
    "\u{a0}Солярис\u{3000};1;5;45000;\u{2003}a\n",
    "Солярис;1;5;45000;a\r\nСталкер;1;6;50000;b\r\n",
    "Солярис;1;5;45000;a\n \t \n\u{a0}\nСталкер;1;6;50000;b\n",
    "Солярис;4294967296;5;45000;a\nСолярис;4294967295;5;45000;b\n",
    "Солярис;1;5;-0;a\nСолярис;1;6;99999999999999999999;b\n",
    "Б;1;1;100;a\nА;1;2;100;b\nВ;1;3;50;c\nВ;1;4;50;d\nа;1;5;100;e\n",
    "Солярис;1;5;x;a\nСолярис;1;6;45000;a\n",
    "Солярис;1;5;45000;a\nСолярис;1;6;45000; a \n",
    ";1;5;45000;a\nСолярис;1;5;45000;\nСолярис;1;5;45000;b;\n",
    "Солярис;1;5;45000;a\rСталкер;1;6;50000;b",
];

#[test]
fn tricky_logs() {
    for log in TRICKY {
        assert_eq!(summarize(log), summarize_naive(log), "{log:?}");
    }
}

/// Журналы из кусков, которые встречаются в хитрых случаях, перемешанных генератором.
#[test]
fn random_logs() {
    let pieces = [
        "Солярис",
        " Сталкер ",
        "\u{a0}Ü",
        "",
        "1",
        "+5",
        "-1",
        "007",
        "4294967296",
        "45000",
        "+0",
        "-0",
        "x",
        "a",
        " a",
        "b",
        "\u{3000}b",
    ];
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    for _ in 0..2000 {
        let mut log = String::new();
        for _ in 0..next() % 30 {
            let fields = 3 + next() % 4;
            let line: Vec<&str> =
                (0..fields).map(|_| pieces[(next() % pieces.len() as u64) as usize]).collect();
            log.push_str(&line.join(";"));
            log.push_str(if next() % 5 == 0 { "\r\n" } else { "\n" });
        }
        assert_eq!(summarize(&log), summarize_naive(&log), "{log:?}");
    }
}
