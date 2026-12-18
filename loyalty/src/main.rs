//! loyalty: акция, семейный счёт через Rc<RefCell> и через обычное владение.

use std::rc::Rc;

use loyalty::Promo;
use loyalty::owned::Family;
use loyalty::shared::{Account, Card};

fn main() {
    let promo = Promo::Both(Box::new(Promo::Percent(10)), Box::new(Promo::Off(5_000)));
    println!("билет по акции: {} ₽", promo.apply(40_000) / 100);

    println!("\nобщий счёт:");
    let account = Account::open(1_000);
    let anna = Card::issue(&account, "Анна");
    let boris = Card::issue(&account, "Борис");
    println!("  владельцев у счёта: {}", Rc::strong_count(&account));
    anna.spend(300);
    boris.spend(200);
    println!("  остаток: {}, держатели: {:?}", boris.balance(), account.borrow().holders());
    drop(boris);
    println!("  после потери карты Бориса: {:?}", account.borrow().holders());
    println!("  владельцев у счёта: {}", Rc::strong_count(&account));

    println!("\nсемья без общих указателей:");
    let mut family = Family::new(1_000);
    let anna = family.issue("Анна");
    let boris = family.issue("Борис");
    family.spend(anna, 300);
    family.spend(boris, 200);
    println!(
        "  остаток: {}, {}: списаний {}",
        family.points,
        family.holder(anna),
        family.uses(anna)
    );
}
