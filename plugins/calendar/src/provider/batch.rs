use acloud::collections as platform;
use acloud::prelude::*;

use super::Stored;

#[derive(Default)]
#[must_use = "nothing changes until apply"]
pub struct Batch(platform::Batch);

impl Batch {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn quietly(self) -> Self {
        Self(self.0.quietly())
    }

    pub fn add(self, calendar: &str, uid: &str, data: String) -> Self {
        Self(self.0.add(calendar, uid, data))
    }

    pub fn replace(self, object: &Stored, data: String) -> Self {
        Self(self.0.replace(&object.sent(), data))
    }

    pub fn remove(self, object: &Stored) -> Self {
        Self(self.0.remove(&object.sent()))
    }

    pub(super) fn move_to(self, object: &Stored, calendar: &str) -> Self {
        Self(self.0.move_to(&object.sent(), calendar))
    }

    pub fn apply(self) -> Result<Vec<String>> {
        self.0.apply().map(|applied| applied.not_notified)
    }
}
