use acloud::prelude::*;

use crate::index;
use crate::store;

const KEPT: i64 = 30 * 86_400;
const ROUNDS: usize = 4;

pub fn empty(now: Timestamp) -> Result<()> {
    let before = Timestamp::from_unix_seconds(now.unix_seconds() - KEPT);
    for _ in 0..ROUNDS {
        let (gone, more) = store::expire(before)?;
        index::forget(&gone.iter().map(i64::to_string).collect::<Vec<_>>())?;
        if !more {
            break;
        }
    }
    Ok(())
}
