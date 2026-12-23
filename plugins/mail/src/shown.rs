use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use crate::mailbox;
use crate::tables::{NewShown, Shown};

pub const SOURCE: i32 = -1;
const KEPT_FOR: i64 = 2 * 3600;

pub fn blob(person: &str, message: &str, part: i32) -> Result<Blob> {
    let held = Shown::query()
        .filter(Shown::PERSON.eq(person.to_owned()))
        .filter(Shown::MESSAGE.eq(message.to_owned()))
        .filter(Shown::PART.eq(part))
        .first()?;
    if let Some(row) = held {
        if let Ok(blob) = blobs::get(&row.blob) {
            Shown {
                seen_at: Timestamp::now(),
                ..row
            }
            .update()?;
            return Ok(blob);
        }
        Shown::delete(row.id)?;
    }
    let blob = match u32::try_from(part) {
        Ok(index) => mailbox::part(message, index)?,
        Err(_) => mailbox::source(message)?,
    };
    blobs::keep(&blob.id)?;
    Shown::insert(NewShown {
        person: person.to_owned(),
        message: message.to_owned(),
        part,
        blob: blob.id.clone(),
        seen_at: Timestamp::now(),
    })?;
    Ok(blob)
}

pub fn sweep() -> Result<()> {
    let old = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() - KEPT_FOR);
    for row in Shown::query().filter(Shown::SEEN_AT.lt(old)).all()? {
        blobs::release(&row.blob)?;
        Shown::delete(row.id)?;
    }
    Ok(())
}
