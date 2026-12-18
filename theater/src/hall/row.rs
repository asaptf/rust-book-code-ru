//! Один ряд зала. Модуль приватный: снаружи крейта рядов не видно.

/// Ряд мест; `true` — место продано.
#[derive(Debug, Clone)]
pub(super) struct Row {
    seats: Vec<bool>,
}

impl Row {
    pub(super) fn new(seats: usize) -> Row {
        Row { seats: vec![false; seats] }
    }

    /// Занимает место (с единицы). `None`, если такого места нет,
    /// `Some(false)`, если оно уже занято.
    pub(super) fn take(&mut self, seat: usize) -> Option<bool> {
        let place = self.seats.get_mut(seat.checked_sub(1)?)?;
        if *place {
            return Some(false);
        }
        *place = true;
        Some(true)
    }

    pub(super) fn free(&self) -> usize {
        self.seats.iter().filter(|taken| !**taken).count()
    }
}
