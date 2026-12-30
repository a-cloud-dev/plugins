use acloud::prelude::*;

use crate::index;
use crate::jobs::{Learning, work};
use crate::store;

const KEPT: i64 = 30 * 86_400;

pub fn empty(now: Timestamp) -> Result<()> {
    let before = Timestamp::from_unix_seconds(now.unix_seconds() - KEPT);
    let (gone, more) = store::expire(before)?;
    index::forget(&gone.iter().map(i64::to_string).collect::<Vec<_>>())?;
    match more {
        true => work::EXPIRE.key("expire").enqueue(&Learning {}),
        false => Ok(()),
    }
}
