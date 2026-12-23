use std::time::Duration;

use acloud::prelude::*;

const BYTES_AS_ONE_CARD: usize = 4_000;

pub struct Budget {
    until: Timestamp,
    cards: usize,
}

impl Budget {
    pub fn new(time: Duration, cards: usize) -> Self {
        Self {
            until: Timestamp::now().plus(time),
            cards,
        }
    }

    pub fn spend(&mut self, cards: usize, bytes: usize) {
        self.cards = self.cards.saturating_sub(cards + bytes / BYTES_AS_ONE_CARD);
    }

    pub fn is_spent(&self) -> bool {
        self.cards == 0 || Timestamp::now() >= self.until
    }
}

#[cfg(test)]
mod tests {
    use super::Budget;
    use std::time::Duration;

    #[test]
    fn many_cards_or_large_pictures_or_time_end_the_work() {
        let mut many = Budget::new(Duration::from_secs(60), 1_000);
        many.spend(999, 0);
        assert!(!many.is_spent());
        many.spend(1, 0);
        assert!(many.is_spent());
        let mut large = Budget::new(Duration::from_secs(60), 1_000);
        large.spend(40, 4_000_000);
        assert!(large.is_spent());
        assert!(Budget::new(Duration::ZERO, 1_000).is_spent());
    }
}
