//! Карты, которые делят один счёт: `Rc<RefCell<…>>` и `Weak`.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// Общий бонусный счёт семьи.
#[derive(Debug, Default)]
pub struct Account {
    pub points: u64,
    /// Карты счёта. `Weak`, чтобы счёт и карты не держали друг друга вечно.
    cards: Vec<Weak<Card>>,
}

impl Account {
    /// Новый счёт, сразу в общей обёртке.
    pub fn open(points: u64) -> Rc<RefCell<Account>> {
        Rc::new(RefCell::new(Account { points, cards: Vec::new() }))
    }

    /// Держатели карт, которые ещё существуют.
    pub fn holders(&self) -> Vec<String> {
        self.cards.iter().filter_map(Weak::upgrade).map(|card| card.holder.clone()).collect()
    }
}

/// Карта члена семьи. Владеет своим именем и делит счёт с другими картами.
#[derive(Debug)]
pub struct Card {
    pub holder: String,
    account: Rc<RefCell<Account>>,
    uses: Cell<u32>,
}

impl Card {
    /// Выпускает карту и регистрирует её в счёте.
    pub fn issue(account: &Rc<RefCell<Account>>, holder: &str) -> Rc<Card> {
        let card = Rc::new(Card {
            holder: holder.to_string(),
            account: Rc::clone(account),
            uses: Cell::new(0),
        });
        account.borrow_mut().cards.push(Rc::downgrade(&card));
        card
    }

    /// Списывает бонусы с общего счёта. `false`, если бонусов не хватает.
    pub fn spend(&self, points: u64) -> bool {
        let mut account = self.account.borrow_mut();
        if account.points < points {
            return false;
        }
        account.points -= points;
        self.uses.set(self.uses.get() + 1);
        true
    }

    /// Остаток на общем счёте.
    pub fn balance(&self) -> u64 {
        self.account.borrow().points
    }

    /// Сколько раз по карте списывали бонусы.
    pub fn uses(&self) -> u32 {
        self.uses.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards_share_one_account() {
        let account = Account::open(1_000);
        let anna = Card::issue(&account, "Анна");
        let boris = Card::issue(&account, "Борис");
        assert!(anna.spend(300));
        assert!(!boris.spend(800));
        assert!(boris.spend(700));
        assert_eq!(anna.balance(), 0);
        assert_eq!((anna.uses(), boris.uses()), (1, 1));
        drop(boris);
        assert_eq!(account.borrow().holders(), ["Анна"]);
        assert_eq!(Rc::strong_count(&account), 2);
    }
}
