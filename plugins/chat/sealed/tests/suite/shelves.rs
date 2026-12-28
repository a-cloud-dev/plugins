use std::collections::BTreeMap;
use std::sync::Mutex;

use async_trait::async_trait;
use chat_sealed::{Change, Shelf, ShelfError};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    Refused,
    KeptButNotTold,
}

#[derive(Debug, Default)]
pub struct Board {
    pub kept: Mutex<BTreeMap<String, Vec<u8>>>,
    pub changes: Mutex<usize>,
    pub fault: Mutex<Option<(usize, Fault)>>,
}

#[async_trait]
impl Shelf for Board {
    async fn names(&self) -> Result<Vec<String>, ShelfError> {
        Ok(self.kept.lock().unwrap().keys().cloned().collect())
    }

    async fn read(&self, names: &[String]) -> Result<Vec<Option<Vec<u8>>>, ShelfError> {
        let kept = self.kept.lock().unwrap();
        Ok(names.iter().map(|name| kept.get(name).cloned()).collect())
    }

    async fn change(&self, change: Change) -> Result<(), ShelfError> {
        let number = {
            let mut changes = self.changes.lock().unwrap();
            *changes += 1;
            *changes
        };
        let fault = *self.fault.lock().unwrap();
        let fault = fault
            .filter(|(at, _)| *at == number)
            .map(|(_, fault)| fault);
        if fault == Some(Fault::Refused) {
            return Err(ShelfError("full".to_owned()));
        }
        let mut kept = self.kept.lock().unwrap();
        for name in change.drop {
            kept.remove(&name);
        }
        kept.extend(change.put);
        match fault {
            Some(_) => Err(ShelfError("gone".to_owned())),
            None => Ok(()),
        }
    }
}
