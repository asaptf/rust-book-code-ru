//! Что лежит на стеке, а что в куче. Запуск: `cargo run -p multiplex --example sizes`.

use std::mem::size_of;

use multiplex::empty_hall;

fn main() {
    println!("[[bool; 8]; 5]  {:>3} байт", size_of::<[[bool; 8]; 5]>());
    println!("Vec<Vec<bool>>  {:>3} байт", size_of::<Vec<Vec<bool>>>());
    println!("String          {:>3} байт", size_of::<String>());

    let hall = empty_hall(12, 20);
    println!("\nзал 12×20: len {}, capacity {}", hall.len(), hall.capacity());
    println!("ряды лежат в куче по адресу    {:p}", hall.as_ptr());

    let moved = hall; // перемещение: копируются 24 байта, куча остаётся на месте
    println!("после перемещения              {:p}", moved.as_ptr());

    let copy = moved.clone(); // клонирование: новая память под все ряды
    println!("у клона                        {:p}", copy.as_ptr());
}
