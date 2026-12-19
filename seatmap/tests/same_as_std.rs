//! Сравнение с исходной версией на std (`with_sqrt/`: HashMap и расстояние через sqrt в
//! f64). Новая версия считает расстояние в целых и при равенстве всегда выбирает по
//! договору: ряд ближе к экрану, потом место левее. Исходная из-за округления иногда
//! нарушала это правило. Тест разрешает расхождение только в таком случае.

mod with_sqrt;

fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn random_hall(seed: &mut u64) -> String {
    let rows = 1 + next(seed) % 12;
    let mut text = String::new();
    for _ in 0..rows {
        let width = 1 + next(seed) % 20;
        for _ in 0..width {
            text.push(match next(seed) % 9 {
                0..=4 => '.',
                5..=7 => 'x',
                _ => ' ',
            });
        }
        text.push('\n');
    }
    text
}

/// Ряд, место и точный квадрат расстояния ×6 (как в `best_free`) по подписи и схеме.
fn exact(text: &str, label: &str) -> (usize, usize, i64) {
    let lines: Vec<&str> = text.trim_matches('\n').split('\n').collect();
    let width = lines.iter().map(|l| l.chars().count()).max().unwrap() as i64;
    let (row, seat) = label.split_once('-').unwrap();
    let (row, seat): (usize, usize) = (row.parse().unwrap(), seat.parse().unwrap());
    let x = lines[row - 1].char_indices().filter(|(_, c)| *c != ' ').nth(seat - 1).unwrap().0;
    let x = lines[row - 1][..x].chars().count() as i64;
    let dx = 6 * x - 3 * (width - 1);
    let dy = 6 * (row as i64 - 1) - 4 * (lines.len() as i64 - 1);
    (row, seat, dx * dx + dy * dy)
}

#[test]
fn best_seat_same_as_with_sqrt_except_rounded_ties() {
    let (mut halls, mut ties) = (0, 0);
    let mut seed = 0x9e37_79b9_7f4a_7c15;
    for _ in 0..5000 {
        let text = random_hall(&mut seed);
        let (Ok(mut old), Ok(mut new)) = (with_sqrt::parse(&text), seatmap::parse(&text)) else {
            continue;
        };
        halls += 1;
        // Занимаем лучшие места по очереди, пока выбор совпадает.
        loop {
            let (a, b) = (old.best_free(), new.best_free());
            if a != b {
                let now = new.render();
                let (a, b) = (exact(&now, &a.unwrap()), exact(&now, &b.unwrap()));
                assert_eq!(a.2, b.2, "разные расстояния: {now:?}");
                assert!((b.0, b.1) < (a.0, a.1), "при равенстве выбрано не по договору: {now:?}");
                ties += 1;
                break;
            }
            let Some(label) = a else { break };
            assert_eq!(old.take(&label), new.take(&label));
        }
    }
    // Расхождения не редки: если занимать лучшие места до конца, равенство с округлением
    // встречается примерно в каждом девятом зале. Выведите их: cargo test -- --nocapture.
    println!("залов {halls}, из них с расхождением на равенстве {ties}");
}
