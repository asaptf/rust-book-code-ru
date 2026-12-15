//! Подсчёт слов в тексте. Логика живёт в библиотеке, чтобы её можно было
//! тестировать отдельно от чтения файлов и разбора аргументов.

use std::collections::HashMap;

use unicode_segmentation::UnicodeSegmentation;

/// Считает, сколько раз встречается каждое слово.
///
/// Слова выделяются по правилам Unicode (UAX #29), поэтому знаки препинания
/// и кавычки в слова не попадают. Регистр не учитывается: «Краб» и «краб» —
/// одно слово.
pub fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.unicode_words() {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}

/// Возвращает `n` самых частых слов, от частых к редким.
///
/// При равной частоте слова идут по алфавиту, чтобы вывод не менялся
/// от запуска к запуску.
pub fn top_words(counts: &HashMap<String, usize>, n: usize) -> Vec<(&str, usize)> {
    let mut top: Vec<(&str, usize)> =
        counts.iter().map(|(word, &count)| (word.as_str(), count)).collect();
    top.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    top.truncate(n);
    top
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_repeated_words() {
        let counts = count_words("краб краб чайка");
        assert_eq!(counts.get("краб"), Some(&2));
        assert_eq!(counts.get("чайка"), Some(&1));
    }

    #[test]
    fn ignores_case() {
        let counts = count_words("Краб КРАБ краб");
        assert_eq!(counts.get("краб"), Some(&3));
    }

    #[test]
    fn punctuation_is_not_part_of_a_word() {
        let counts = count_words("«Краб, иди домой!» — крикнула чайка.");
        assert_eq!(counts.get("краб"), Some(&1));
        assert_eq!(counts.get("домой"), Some(&1));
        assert_eq!(counts.get("—"), None);
        assert_eq!(counts.len(), 5);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("").is_empty());
        assert!(count_words("  — … !  ").is_empty());
    }

    #[test]
    fn top_is_sorted_by_count_then_alphabetically() {
        let counts = count_words("море песок краб краб море краб");
        assert_eq!(top_words(&counts, 3), vec![("краб", 3), ("море", 2), ("песок", 1)]);
    }

    #[test]
    fn ties_are_broken_alphabetically() {
        let counts = count_words("чайка море краб");
        assert_eq!(top_words(&counts, 2), vec![("краб", 1), ("море", 1)]);
    }

    #[test]
    fn top_never_returns_more_than_there_is() {
        let counts = count_words("краб");
        assert_eq!(top_words(&counts, 10), vec![("краб", 1)]);
    }
}
