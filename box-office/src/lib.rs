//! Касса кинотеатра с несколькими залами. Зал — `Vec` рядов, ряд — `Vec`
//! мест, `true` значит «место занято». В отличие от главы 7, функции не
//! забирают зал во владение: читают по ссылке `&Hall`, меняют по `&mut Hall`.

/// Зал: `hall[row][col]`, ряды и места считаются с нуля.
pub type Hall = Vec<Vec<bool>>;

/// Несколько мест подряд: ряд, первое место и сколько мест.
pub type Block = (usize, usize, usize);

/// Пустой зал на `rows` рядов по `cols` мест.
pub fn empty_hall(rows: usize, cols: usize) -> Hall {
    vec![vec![false; cols]; rows]
}

/// Порядок, в котором выбираем ряды: от центрального к краям.
fn row_order(rows: usize) -> Vec<usize> {
    let mut order = Vec::with_capacity(rows);
    if rows == 0 {
        return order;
    }
    let center = (rows - 1) / 2;
    order.push(center);

    let mut step = 1;
    while order.len() < rows {
        if center + step < rows {
            order.push(center + step);
        }
        if step <= center {
            order.push(center - step);
        }
        step += 1;
    }
    order
}

/// Сколько в зале свободных мест.
pub fn free_seats(hall: &Hall) -> usize {
    let mut count = 0;
    for row in hall {
        for &taken in row {
            if !taken {
                count += 1;
            }
        }
    }
    count
}

/// Ищет `n` свободных мест подряд, перебирая ряды от центра к краям.
pub fn find_block(hall: &Hall, n: usize) -> Option<(usize, usize)> {
    if n == 0 {
        return None;
    }
    for row in row_order(hall.len()) {
        let mut free_in_a_row = 0;
        for (col, &taken) in hall[row].iter().enumerate() {
            if taken {
                free_in_a_row = 0;
                continue;
            }
            free_in_a_row += 1;
            if free_in_a_row == n {
                return Some((row, col + 1 - n));
            }
        }
    }
    None
}

/// Сажает компанию из `n` человек прямо в переданном зале: вместе, если
/// получится, иначе частями. Возвращает занятые блоки. Если мест не хватает,
/// возвращает `None`, и зал не меняется.
pub fn seat_group(hall: &mut Hall, n: usize) -> Option<Vec<Block>> {
    if n == 0 || free_seats(hall) < n {
        return None;
    }
    let mut blocks = Vec::new();
    let mut left = n;
    while left > 0 {
        let mut size = left;
        let (row, start) = loop {
            if let Some(found) = find_block(hall, size) {
                break found;
            }
            // Свободных мест не меньше `left`, поэтому блок из одного места
            // найдётся всегда и до нуля `size` не дойдёт.
            size -= 1;
        };
        for seat in hall[row].iter_mut().skip(start).take(size) {
            *seat = true;
        }
        blocks.push((row, start, size));
        left -= size;
    }
    Some(blocks)
}

/// Занятые места зала, сгруппированные в блоки: несколько занятых мест подряд
/// в одном ряду считаем одной компанией.
pub fn taken_blocks(hall: &Hall) -> Vec<Block> {
    let mut blocks = Vec::new();
    for (row, seats) in hall.iter().enumerate() {
        let mut start = 0;
        let mut size = 0;
        for (col, &taken) in seats.iter().enumerate() {
            if taken {
                if size == 0 {
                    start = col;
                }
                size += 1;
            } else if size > 0 {
                blocks.push((row, start, size));
                size = 0;
            }
        }
        if size > 0 {
            blocks.push((row, start, size));
        }
    }
    blocks
}

/// Зал, в котором больше всего свободных мест. Возвращает ссылку на зал внутри
/// `halls`: копировать его незачем.
pub fn emptiest(halls: &[Hall]) -> Option<&Hall> {
    let mut best: Option<&Hall> = None;
    for hall in halls {
        match best {
            Some(b) if free_seats(b) >= free_seats(hall) => {}
            _ => best = Some(hall),
        }
    }
    best
}

/// Зал `from` закрывают: всех его зрителей пересаживаем в зал `to`, каждую
/// компанию (блок занятых мест подряд) — вместе, если получится.
///
/// Возвращает новые места в зале `to`. Если номера залов неверны или мест не
/// хватает, возвращает `None`, и оба зала остаются как были.
pub fn transfer(halls: &mut [Hall], from: usize, to: usize) -> Option<Vec<Block>> {
    if from == to || from >= halls.len() || to >= halls.len() {
        return None;
    }

    // Шаг 1: только читаем залы. Общие ссылки живут до конца шага.
    let groups = taken_blocks(&halls[from]);
    let total: usize = groups.iter().map(|&(_, _, size)| size).sum();
    if free_seats(&halls[to]) < total {
        return None;
    }

    // Шаг 2: меняем зал `to`. Единственная изменяемая ссылка — на него.
    let mut seated = Vec::new();
    for (_, _, size) in groups {
        seated.extend(seat_group(&mut halls[to], size)?);
    }

    // Шаг 3: освобождаем зал `from`. Ссылка на `to` к этому времени не нужна.
    for row in &mut halls[from] {
        for seat in row.iter_mut() {
            *seat = false;
        }
    }
    Some(seated)
}

/// Схема зала: `x` — занято, `.` — свободно.
pub fn render(hall: &Hall) -> String {
    let mut out = String::new();
    for row in hall {
        for &taken in row {
            out.push(if taken { 'x' } else { '.' });
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn taken_seats(hall: &Hall) -> usize {
        let total: usize = hall.iter().map(Vec::len).sum();
        total - free_seats(hall)
    }

    #[test]
    fn group_is_seated_in_place() {
        let mut hall = empty_hall(5, 8);
        assert_eq!(seat_group(&mut hall, 4), Some(vec![(2, 0, 4)]));
        assert_eq!(seat_group(&mut hall, 4), Some(vec![(2, 4, 4)]));
        assert_eq!(taken_seats(&hall), 8);
    }

    #[test]
    fn failed_seating_changes_nothing() {
        let mut hall = empty_hall(2, 3);
        hall[0][1] = true;
        let before = hall.clone(); // копия только для сравнения в тесте
        assert_eq!(seat_group(&mut hall, 6), None);
        assert_eq!(hall, before);
    }

    #[test]
    fn blocks_of_taken_seats() {
        let mut hall = empty_hall(2, 6);
        hall[0][0] = true;
        hall[0][1] = true;
        hall[0][3] = true;
        hall[1][4] = true;
        hall[1][5] = true;
        assert_eq!(taken_blocks(&hall), vec![(0, 0, 2), (0, 3, 1), (1, 4, 2)]);
    }

    #[test]
    fn emptiest_hall_is_found_by_reference() {
        let mut halls = vec![empty_hall(2, 2), empty_hall(3, 3), empty_hall(1, 1)];
        assert_eq!(emptiest(&halls), Some(&halls[1]));
        seat_group(&mut halls[1], 8);
        assert_eq!(emptiest(&halls), Some(&halls[0]));
        assert_eq!(emptiest(&[]), None);
    }

    #[test]
    fn transfer_moves_everyone() {
        let mut halls = vec![empty_hall(3, 4), empty_hall(5, 8)];
        seat_group(&mut halls[0], 3);
        seat_group(&mut halls[0], 4);
        let seated = transfer(&mut halls, 0, 1).unwrap();
        assert_eq!(seated, vec![(2, 0, 3), (2, 3, 4)]);
        assert_eq!(taken_seats(&halls[0]), 0);
        assert_eq!(taken_seats(&halls[1]), 7);
    }

    #[test]
    fn transfer_without_room_changes_nothing() {
        let mut halls = vec![empty_hall(2, 4), empty_hall(1, 4)];
        seat_group(&mut halls[0], 6);
        let before = halls.clone();
        assert_eq!(transfer(&mut halls, 0, 1), None);
        assert_eq!(halls, before);
    }

    #[test]
    fn transfer_rejects_bad_hall_numbers() {
        let mut halls = vec![empty_hall(1, 1), empty_hall(1, 1)];
        assert_eq!(transfer(&mut halls, 0, 0), None);
        assert_eq!(transfer(&mut halls, 0, 2), None);
        assert_eq!(transfer(&mut halls, 5, 1), None);
    }
}
