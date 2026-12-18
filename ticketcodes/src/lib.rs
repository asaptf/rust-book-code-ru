//! Выдача билетов за день: у каждого сеанса своя нумерация, у каждого билета —
//! код для проверки на входе.
//!
//! Правило: билеты сеанса нумеруются с 1 в порядке продаж. Покупатель, купивший
//! раньше, получает меньший номер.

use std::collections::HashMap;

use rayon::prelude::*;

/// Продажа из журнала кассы.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sale {
    pub show: u32,
    pub customer: u32,
}

/// Выданный билет.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ticket {
    pub show: u32,
    pub customer: u32,
    pub number: u32,
    pub code: u64,
}

/// Код билета: `rounds` раундов перемешивания секрета, сеанса и номера.
/// Чем больше раундов, тем дороже подделать код и тем дольше его считать.
pub fn stamp(secret: u64, show: u32, number: u32, rounds: u32) -> u64 {
    let mut x = secret ^ (u64::from(show) << 32 | u64::from(number));
    for _ in 0..rounds {
        // Шаги из splitmix64.
        x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        x ^= x >> 31;
    }
    x
}

/// Номера по порядку продаж: дёшево и только последовательно.
fn numbers(sales: &[Sale]) -> Vec<u32> {
    let mut next: HashMap<u32, u32> = HashMap::new();
    sales
        .iter()
        .map(|sale| {
            let n = next.entry(sale.show).or_insert(0);
            *n += 1;
            *n
        })
        .collect()
}

/// Последовательная версия.
pub fn issue(sales: &[Sale], secret: u64, rounds: u32) -> Vec<Ticket> {
    sales
        .iter()
        .zip(numbers(sales))
        .map(|(sale, number)| Ticket {
            show: sale.show,
            customer: sale.customer,
            number,
            code: stamp(secret, sale.show, number, rounds),
        })
        .collect()
}

/// Параллельная версия: номера — последовательно, коды — на всех ядрах.
/// `collect` у rayon сохраняет порядок, поэтому результат совпадает с [`issue`].
pub fn issue_par(sales: &[Sale], secret: u64, rounds: u32) -> Vec<Ticket> {
    let numbers = numbers(sales);
    sales
        .par_iter()
        .zip(numbers.par_iter())
        .map(|(sale, &number)| Ticket {
            show: sale.show,
            customer: sale.customer,
            number,
            code: stamp(secret, sale.show, number, rounds),
        })
        .collect()
}
