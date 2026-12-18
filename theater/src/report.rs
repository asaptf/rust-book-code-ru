//! Формат строк отчёта. Нужен только внутри крейта.

use crate::money::Money;

/// «Зал 1: продано 3, выручка 1200,00 ₽».
pub(crate) fn line(hall: &str, sold: usize, revenue: Money) -> String {
    format!("{hall}: продано {sold}, выручка {revenue}")
}
