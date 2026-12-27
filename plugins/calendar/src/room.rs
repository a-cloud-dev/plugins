use acloud::prelude::*;
use acloud::serde_json;
use serde::Serialize;

pub const EVENTS: usize = 400 * 1024;
pub const TASKS: usize = 300 * 1024;

pub struct Room {
    left: usize,
}

impl Room {
    pub const fn of(bytes: usize) -> Self {
        Self { left: bytes }
    }

    pub fn takes(&mut self, one: &impl Serialize) -> Result<bool> {
        let size = serde_json::to_string(one).map_err(Error::internal)?.len();
        let is_fitting = size <= self.left;
        if is_fitting {
            self.left -= size;
        }
        Ok(is_fitting)
    }
}
