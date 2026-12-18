//! Та же семья без общих указателей: счёт владеет данными, карта — это номер.

/// Номер карты в семье.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardId(usize);

/// Семья: один счёт, список держателей и число списаний по каждой карте.
#[derive(Debug, Default)]
pub struct Family {
    pub points: u64,
    holders: Vec<String>,
    uses: Vec<u32>,
}

impl Family {
    pub fn new(points: u64) -> Family {
        Family { points, ..Family::default() }
    }

    /// Выпускает карту и возвращает её номер.
    pub fn issue(&mut self, holder: &str) -> CardId {
        self.holders.push(holder.to_string());
        self.uses.push(0);
        CardId(self.holders.len() - 1)
    }

    /// Списывает бонусы по карте. `false`, если бонусов не хватает.
    pub fn spend(&mut self, card: CardId, points: u64) -> bool {
        if self.points < points {
            return false;
        }
        self.points -= points;
        self.uses[card.0] += 1;
        true
    }

    pub fn holder(&self, card: CardId) -> &str {
        &self.holders[card.0]
    }

    pub fn uses(&self, card: CardId) -> u32 {
        self.uses[card.0]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn family_spends_from_one_account() {
        let mut family = Family::new(1_000);
        let anna = family.issue("Анна");
        let boris = family.issue("Борис");
        assert!(family.spend(anna, 300));
        assert!(!family.spend(boris, 800));
        assert_eq!(family.points, 700);
        assert_eq!((family.uses(anna), family.holder(boris)), (1, "Борис"));
    }
}
