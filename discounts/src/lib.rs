//! Скидка на весь чек, разложенная по строкам, и чек в текстовом виде.

use std::fmt;

/// Раскладывает скидку `discount` по строкам с ценами `prices` пропорционально цене.
///
/// Суммы в копейках. Каждая строка получает свою долю, округлённую вниз; оставшиеся
/// копейки достаются строкам с наибольшим отброшенным остатком, при равенстве — тем,
/// что раньше в чеке. Сумма долей равна скидке, доля строки не больше её цены.
///
/// `None`, если скидка больше суммы чека.
///
/// ```
/// assert_eq!(discounts::spread(100, &[100, 200]), Some(vec![33, 67]));
/// ```
pub fn spread(discount: u64, prices: &[u64]) -> Option<Vec<u64>> {
    let total: u128 = prices.iter().map(|&price| u128::from(price)).sum();
    if u128::from(discount) > total {
        return None;
    }
    if total == 0 {
        return Some(vec![0; prices.len()]);
    }
    let discount = u128::from(discount);
    let mut shares = Vec::with_capacity(prices.len());
    let mut rests = Vec::with_capacity(prices.len());
    for (index, &price) in prices.iter().enumerate() {
        let exact = discount * u128::from(price);
        shares.push(exact / total);
        rests.push((exact % total, index));
    }
    let given: u128 = shares.iter().sum();
    // Больший остаток раньше, при равных — меньший индекс.
    rests.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for &(_, index) in rests.iter().take((discount - given) as usize) {
        shares[index] += 1;
    }
    // Каждая доля не больше цены строки, а цена помещается в u64.
    shares.into_iter().map(|share| u64::try_from(share).ok()).collect()
}

/// Строка чека.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub title: String,
    pub price: u64,
    pub qty: u32,
}

/// Ошибка разбора текста чека.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// В строке не три поля.
    Fields { line: usize },
    /// Цена или количество — не число.
    Number { line: usize },
    /// Обратная косая черта в конце названия или перед неизвестным символом.
    Escape { line: usize },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Fields { line } => write!(f, "строка {line}: нужно три поля через ';'"),
            ParseError::Number { line } => write!(f, "строка {line}: цена и количество — числа"),
            ParseError::Escape { line } => {
                write!(f, "строка {line}: неверная escape-последовательность")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// Чек в текст: строка на позицию, поля через `;`. В названии `\`, `;` и перевод
/// строки экранируются обратной косой чертой.
pub fn to_text(lines: &[Line]) -> String {
    let mut out = String::new();
    for line in lines {
        for c in line.title.chars() {
            match c {
                '\\' => out.push_str("\\\\"),
                ';' => out.push_str("\\;"),
                '\n' => out.push_str("\\n"),
                c => out.push(c),
            }
        }
        out.push_str(&format!(";{};{}\n", line.price, line.qty));
    }
    out
}

/// Разбирает текст, записанный [`to_text`].
pub fn parse(text: &str) -> Result<Vec<Line>, ParseError> {
    let mut lines = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = index + 1;
        let mut fields = Vec::new();
        let mut field = String::new();
        let mut chars = raw.chars();
        while let Some(c) = chars.next() {
            match c {
                '\\' => match chars.next() {
                    Some('\\') => field.push('\\'),
                    Some(';') => field.push(';'),
                    Some('n') => field.push('\n'),
                    _ => return Err(ParseError::Escape { line }),
                },
                ';' => fields.push(std::mem::take(&mut field)),
                c => field.push(c),
            }
        }
        fields.push(field);
        let [title, price, qty] =
            <[String; 3]>::try_from(fields).map_err(|_| ParseError::Fields { line })?;
        let price = price.parse().map_err(|_| ParseError::Number { line })?;
        let qty = qty.parse().map_err(|_| ParseError::Number { line })?;
        lines.push(Line { title, price, qty });
    }
    Ok(lines)
}
