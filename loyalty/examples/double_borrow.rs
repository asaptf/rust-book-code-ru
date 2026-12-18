//! Два заёма RefCell одновременно: компилируется, падает при запуске.

use loyalty::shared::{Account, Card};

fn main() {
    let account = Account::open(1_000);
    let anna = Card::issue(&account, "Анна");
    let reading = account.borrow();
    println!("держатели: {:?}", reading.holders());
    anna.spend(100);
    println!("остаток: {}", reading.points);
}
