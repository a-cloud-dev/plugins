use std::cell::Cell;

use acloud::serde_json::Value;

const FULL: usize = 400_000;
const OVER: usize = 700_000;

#[derive(Default)]
pub struct Purse(Cell<usize>);

impl Purse {
    pub fn left(&self, limit: u32) -> u32 {
        match self.0.get() {
            spent if spent >= OVER => 0,
            spent if spent >= FULL => limit.min(1),
            _ => limit,
        }
    }

    pub fn spend(&self, told: &[Value]) {
        let weight: usize = told.iter().map(|one| one.to_string().len()).sum();
        self.0.set(self.0.get().saturating_add(weight));
    }
}
