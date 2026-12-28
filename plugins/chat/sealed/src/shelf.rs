use std::collections::BTreeMap;

use async_trait::async_trait;
use matrix_sdk_common::AsyncTraitDeps;

#[derive(Clone, Debug, thiserror::Error)]
#[error("the store on this device answered: {0}")]
pub struct ShelfError(pub String);

const SAID: [&str; 5] = ["emptied", "full", "ended", "unavailable", "damaged"];

impl ShelfError {
    #[must_use]
    pub fn code(&self) -> &'static str {
        let said = SAID.into_iter().find(|code| *code == self.0);
        said.unwrap_or("store")
    }
}

#[derive(Clone, Debug, Default)]
pub struct Change {
    pub put: BTreeMap<String, Vec<u8>>,
    pub drop: Vec<String>,
}

impl Change {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.put.is_empty() && self.drop.is_empty()
    }

    pub(crate) fn then(&mut self, later: Self) {
        for name in later.drop {
            self.put.remove(&name);
            if !self.drop.contains(&name) {
                self.drop.push(name);
            }
        }
        for (name, bytes) in later.put {
            self.drop.retain(|one| *one != name);
            self.put.insert(name, bytes);
        }
    }
}

#[cfg_attr(target_family = "wasm", async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait)]
pub trait Shelf: AsyncTraitDeps {
    async fn names(&self) -> Result<Vec<String>, ShelfError>;
    async fn read(&self, names: &[String]) -> Result<Vec<Option<Vec<u8>>>, ShelfError>;
    async fn change(&self, change: Change) -> Result<(), ShelfError>;
}
