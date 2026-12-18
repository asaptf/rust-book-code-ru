use loyalclub::{Club, Guest, Hall, MoveError, Poster, move_audience};

#[test]
fn bonuses_for_regulars() {
    let mut club = Club::default();
    club.guests.push(Guest { id: 1, name: "Анна".to_string(), visits: 12 });
    club.guests.push(Guest { id: 2, name: "Вера".to_string(), visits: 3 });
    club.give_bonuses();
    assert_eq!(club.bonus_log, [1]);
    assert_eq!(club.points_issued, 100);
}

#[test]
fn audience_moves_both_ways() {
    let mut halls = vec![Hall { number: 1, taken: vec![5, 6] }, Hall { number: 2, taken: vec![1] }];
    move_audience(&mut halls, 0, 1).unwrap();
    assert!(halls[0].taken.is_empty());
    assert_eq!(halls[1].taken, [1, 5, 6]);
    move_audience(&mut halls, 1, 0).unwrap();
    assert_eq!(halls[0].taken, [1, 5, 6]);
}

#[test]
fn same_hall_and_missing_hall_are_errors_not_silence() {
    let mut halls = [Hall { number: 1, taken: vec![5, 6] }];
    assert_eq!(move_audience(&mut halls, 0, 0), Err(MoveError::SameHall));
    assert_eq!(move_audience(&mut halls, 0, 1), Err(MoveError::NoSuchHall(1)));
    assert_eq!(move_audience(&mut halls, 3, 0), Err(MoveError::NoSuchHall(3)));
    assert_eq!(halls[0].taken, [5, 6]);
}

#[test]
fn banner_is_the_longest_title_in_capitals() {
    let poster = Poster { films: vec!["Дюна".to_string(), "Брат 2".to_string()] };
    assert_eq!(poster.banner(), "БРАТ 2");
    assert_eq!(Poster::default().banner(), "");
}
