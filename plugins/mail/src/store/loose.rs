use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;

use super::tables::{Loose, NewLoose};

const AT_ONCE: i64 = 200;

pub fn keep(bytes: &[u8]) -> Result<Blob> {
    let blob = blobs::store("piece", "application/octet-stream", bytes)?;
    blob.keep()?;
    Loose::insert(NewLoose {
        blob: blob.id.clone(),
        since: Timestamp::now(),
    })?;
    Ok(blob)
}

pub fn let_go(id: &str) -> Result<()> {
    let gone = statement("DELETE FROM loose WHERE blob = $1")
        .bind(id.to_owned())
        .execute()?;
    if gone > 0 {
        blobs::release(id)?;
    }
    Ok(())
}

pub fn sweep() -> Result<()> {
    let old = statement("SELECT blob FROM loose WHERE since < now() - interval '1 day' LIMIT $1")
        .bind(AT_ONCE)
        .rows::<(String,)>()?;
    for (blob,) in old {
        let_go(&blob)?;
    }
    Ok(())
}
