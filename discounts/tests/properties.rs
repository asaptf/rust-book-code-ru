//! Свойства скидки и записи чека: вместо конкретных примеров — то, что верно всегда.

use discounts::{Line, parse, spread, to_text};
use proptest::prelude::*;

/// Цены вперемешку: бесплатные позиции, маленькие (часто совпадают, это ничьи) и
/// огромные (переполнение).
fn price() -> impl Strategy<Value = u64> {
    prop_oneof![Just(0), 1..100u64, any::<u64>()]
}

proptest! {
    #[test]
    fn shares_add_up_to_the_discount(
        prices in prop::collection::vec(price(), 0..20),
        discount in prop_oneof![any::<u64>(), 0..1_000u64],
    ) {
        let total: u128 = prices.iter().map(|&p| u128::from(p)).sum();
        match spread(discount, &prices) {
            None => prop_assert!(u128::from(discount) > total),
            Some(shares) => {
                prop_assert_eq!(shares.len(), prices.len());
                let sum: u128 = shares.iter().map(|&s| u128::from(s)).sum();
                prop_assert_eq!(sum, u128::from(discount));
                for (&share, &price) in shares.iter().zip(&prices) {
                    prop_assert!(share <= price);
                }
            }
        }
    }

    #[test]
    fn each_share_is_within_a_kopeck_of_the_exact_proportion(
        prices in prop::collection::vec(1..1_000_000u64, 1..20),
        percent in 0..=100u64,
    ) {
        let total: u64 = prices.iter().sum();
        let discount = total * percent / 100;
        let shares = spread(discount, &prices).expect("скидка не больше суммы");
        for (&share, &price) in shares.iter().zip(&prices) {
            // share ≈ discount * price / total, ошибка меньше одной копейки.
            let exact = u128::from(discount) * u128::from(price);
            let ours = u128::from(share) * u128::from(total);
            prop_assert!(ours.abs_diff(exact) < u128::from(total), "{share} для цены {price}");
        }
    }

    #[test]
    fn equal_prices_get_equal_shares_and_the_earlier_one_wins_the_kopeck(
        prices in prop::collection::vec(1..5u64, 1..20),
        discount in 0..100u64,
    ) {
        let total: u64 = prices.iter().sum();
        prop_assume!(discount <= total);
        let shares = spread(discount, &prices).expect("скидка не больше суммы");
        for i in 0..prices.len() {
            for j in i + 1..prices.len() {
                if prices[i] == prices[j] {
                    prop_assert!(shares[i] == shares[j] || shares[i] == shares[j] + 1);
                }
            }
        }
    }

    #[test]
    fn text_round_trip(lines in prop::collection::vec(line(), 0..10)) {
        prop_assert_eq!(parse(&to_text(&lines)), Ok(lines));
    }
}

fn line() -> impl Strategy<Value = Line> {
    // Название — любые символы, включая `;`, `\` и перевод строки.
    (any::<String>(), prop::sample::select(vec![';', '\\', '\n']), any::<u64>(), any::<u32>())
        .prop_map(|(mut title, special, price, qty)| {
            // Вставляем на границе символа: середина в байтах может попасть внутрь буквы.
            let middle =
                title.char_indices().nth(title.chars().count() / 2).map_or(title.len(), |(i, _)| i);
            title.insert(middle, special);
            Line { title, price, qty }
        })
}

#[test]
fn edge_cases_by_hand() {
    assert_eq!(spread(0, &[0, 0]), Some(vec![0, 0]));
    assert_eq!(spread(300, &[100, 200]), Some(vec![100, 200]));
    assert_eq!(spread(301, &[100, 200]), None);
    assert_eq!(spread(1, &[]), None);
}
