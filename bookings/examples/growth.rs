//! Как растёт вектор: длина и ёмкость после каждого push.

fn main() {
    let mut seats: Vec<u64> = Vec::new();
    let mut last = seats.capacity();
    println!("len 0, capacity {last}");
    for i in 1..=40u64 {
        seats.push(i);
        if seats.capacity() != last {
            last = seats.capacity();
            println!("len {}, capacity {last}", seats.len());
        }
    }
}
