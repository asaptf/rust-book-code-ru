use seatbits::{Hall, Taken};

#[test]
fn take_and_list() {
    let mut hall = Hall::new(2, 3).unwrap();
    assert_eq!(hall.take(1, 2).unwrap(), Taken::Now);
    assert_eq!(hall.take(1, 2).unwrap(), Taken::Already);
    assert_eq!(hall.free_seats(), vec![1001, 1003, 2001, 2002, 2003]);
}

#[test]
fn errors() {
    assert!(Hall::new(0, 5).is_err());
    let mut hall = Hall::new(2, 2).unwrap();
    assert!(hall.take(3, 1).is_err());
}
