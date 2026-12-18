//! Сколько места занимают обычная ссылка, ссылка на трейт-объект и Box.

use std::mem::size_of;

use till::{Item, Line, Snack};

fn main() {
    println!("&Snack           {:>2} байт", size_of::<&Snack>());
    println!("&dyn Item        {:>2} байт", size_of::<&dyn Item>());
    println!("Box<Snack>       {:>2} байт", size_of::<Box<Snack>>());
    println!("Box<dyn Item>    {:>2} байт", size_of::<Box<dyn Item>>());
    println!("Snack            {:>2} байт", size_of::<Snack>());
    println!("Line             {:>2} байт", size_of::<Line>());
}
