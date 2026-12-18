//! Рассадка в залах любого размера. Зал — `Vec` рядов, ряд — `Vec` мест,
//! `true` значит «место занято». Размер зала известен только при запуске,
//! поэтому массивы фиксированной длины из главы 6 здесь не подходят.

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

/// Сколько в зале свободных мест. Зал только читаем, поэтому берём его
/// взаймы (`&Hall`), а не во владение.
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
/// Возвращает ряд и номер первого места, `None` — если таких мест нет.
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

/// Сажает компанию из `n` человек: вместе, если получится, иначе частями,
/// каждый раз занимая самый длинный подходящий кусок ряда.
///
/// Зал переходит во владение функции. Если мест хватило, она возвращает
/// новый зал и занятые блоки. Если нет — `Err` с тем же залом, нетронутым:
/// вызывающий код получает своё обратно.
pub fn seat_group(hall: Hall, n: usize) -> Result<(Hall, Vec<Block>), Hall> {
    if n == 0 || free_seats(&hall) < n {
        return Err(hall);
    }

    let mut hall = hall;
    let mut blocks = Vec::new();
    let mut left = n;
    while left > 0 {
        let mut size = left;
        let (row, start) = loop {
            if let Some(found) = find_block(&hall, size) {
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
    Ok((hall, blocks))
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
    fn group_sits_together_in_center_row() {
        let (hall, blocks) = seat_group(empty_hall(5, 8), 4).unwrap();
        assert_eq!(blocks, vec![(2, 0, 4)]);
        assert_eq!(taken_seats(&hall), 4);
    }

    #[test]
    fn big_group_is_split() {
        let (_, blocks) = seat_group(empty_hall(5, 8), 11).unwrap();
        assert_eq!(blocks, vec![(2, 0, 8), (3, 0, 3)]);
    }

    #[test]
    fn halls_of_any_size_work() {
        let (hall, blocks) = seat_group(empty_hall(12, 20), 20).unwrap();
        assert_eq!(blocks, vec![(5, 0, 20)]);
        assert_eq!(taken_seats(&hall), 20);
    }

    #[test]
    fn failure_gives_the_hall_back_untouched() {
        let mut hall = empty_hall(2, 3);
        hall[0][1] = true;
        let expected = hall.clone(); // копия только для сравнения в тесте
        let back = seat_group(hall, 6).unwrap_err();
        assert_eq!(back, expected);
    }

    #[test]
    fn zero_people_is_an_error() {
        assert!(seat_group(empty_hall(1, 1), 0).is_err());
    }

    #[test]
    fn groups_one_after_another() {
        let mut hall = empty_hall(3, 4);
        for n in 1..=12 {
            hall = match seat_group(hall, n) {
                Ok((after, _)) => after,
                Err(back) => back,
            };
        }
        // 1 + 2 + 3 + 4 = 10 мест заняты, пятая компания уже не влезает
        assert_eq!(taken_seats(&hall), 10);
    }

    #[test]
    fn empty_hall_has_no_rows_to_search() {
        assert_eq!(find_block(&empty_hall(0, 0), 1), None);
        assert_eq!(render(&empty_hall(0, 5)), "");
    }
}
