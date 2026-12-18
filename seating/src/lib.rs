//! Рассадка группы зрителей в зале.

use std::cmp::Reverse;

/// Место в зале. Ряды и места нумеруются с единицы.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Seat {
    pub row: usize,
    pub number: usize,
}

/// Зал: прямоугольник из рядов, каждое место свободно или занято.
#[derive(Debug, Clone)]
pub struct Hall {
    taken: Vec<Vec<bool>>,
}

impl Hall {
    /// Пустой зал из `rows` рядов по `seats` мест.
    pub fn new(rows: usize, seats: usize) -> Hall {
        Hall { taken: vec![vec![false; seats]; rows] }
    }

    /// Отмечает место занятым. Места вне зала игнорируются.
    pub fn take(&mut self, seat: Seat) {
        if let Some(cell) = self.cell_mut(seat) {
            *cell = true;
        }
    }

    /// Свободно ли место. Место вне зала не свободно.
    pub fn is_free(&self, seat: Seat) -> bool {
        seat.row >= 1
            && seat.number >= 1
            && self.taken.get(seat.row - 1).and_then(|row| row.get(seat.number - 1)) == Some(&false)
    }

    pub fn rows(&self) -> usize {
        self.taken.len()
    }

    pub fn seats_per_row(&self) -> usize {
        self.taken.first().map_or(0, Vec::len)
    }

    fn cell_mut(&mut self, seat: Seat) -> Option<&mut bool> {
        let row = self.taken.get_mut(seat.row.checked_sub(1)?)?;
        row.get_mut(seat.number.checked_sub(1)?)
    }
}

/// Подбирает группе `size` мест подряд в одном ряду.
///
/// Правила, по порядку важности:
/// 1. Все места в одном ряду, подряд.
/// 2. После рассадки в ряду не остаётся одиночного свободного места, которого не было
///    до неё: такое место потом никто не купит.
/// 3. Ряд как можно ближе к середине зала; из двух одинаково близких — дальний от экрана.
/// 4. В ряду — как можно ближе к центру; из двух одинаково близких — левее.
///
/// `None`, если группу посадить нельзя.
pub fn allocate(hall: &Hall, size: usize) -> Option<Vec<Seat>> {
    let (rows, seats) = (hall.rows(), hall.seats_per_row());
    if size == 0 || size > seats {
        return None;
    }
    let block = |row: usize, first: usize| -> Vec<Seat> {
        (first..first + size).map(|number| Seat { row, number }).collect()
    };
    (1..=rows)
        .flat_map(|row| (1..=seats - size + 1).map(move |first| (row, first)))
        .filter(|&(row, first)| {
            let candidate = block(row, first);
            candidate.iter().all(|&seat| hall.is_free(seat)) && !leaves_orphan(hall, &candidate)
        })
        .min_by_key(|&(row, first)| {
            (
                // Удвоенные расстояния, чтобы середина между двумя рядами была целой.
                (2 * row).abs_diff(rows + 1),
                Reverse(row),
                (2 * first + size - 1).abs_diff(seats + 1),
                first,
            )
        })
        .map(|(row, first)| block(row, first))
}

/// Оставит ли блок новое одиночное свободное место слева или справа от себя.
fn leaves_orphan(hall: &Hall, block: &[Seat]) -> bool {
    let (Some(first), Some(last)) = (block.first(), block.last()) else {
        return false;
    };
    let row = first.row;
    let free = |number: usize| number >= 1 && hall.is_free(Seat { row, number });
    let left_orphan = first.number >= 2 && free(first.number - 1) && !free(first.number - 2);
    let right_orphan = free(last.number + 1) && !free(last.number + 2);
    left_orphan || right_orphan
}
