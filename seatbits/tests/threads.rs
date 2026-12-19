//! Залы в разных потоках: каждый поток получает текст своей ошибки.

use seatbits::Hall;

#[test]
fn each_thread_reads_its_own_error() {
    let handles: Vec<_> = (0..8u32)
        .map(|t| {
            std::thread::spawn(move || {
                for i in 0..2000 {
                    let cols = 2000 + t * 10_000 + i;
                    let error = Hall::new(5, cols).err().expect("размер вне 1..=1000");
                    assert_eq!(error.0, format!("bad hall size 5x{cols}"));
                }
            })
        })
        .collect();
    for handle in handles {
        handle.join().unwrap();
    }
}

#[test]
fn hall_moves_to_another_thread() {
    let mut hall = Hall::new(1, 3).unwrap();
    hall.take(1, 2).unwrap();
    let seats = std::thread::spawn(move || hall.free_seats()).join().unwrap();
    assert_eq!(seats, vec![1001, 1003]);
}
