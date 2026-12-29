use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use crate::mailbox;
use crate::tables::{NewShown, Shown};

const KEPT_FOR: i64 = 2 * 3600;

pub fn held(person: &str, message: &str, part: i32) -> Result<Option<Blob>> {
    let row = Shown::query()
        .filter(Shown::PERSON.eq(person.to_owned()))
        .filter(Shown::MESSAGE.eq(message.to_owned()))
        .filter(Shown::PART.eq(part))
        .first()?;
    let Some(row) = row else {
        return Ok(None);
    };
    let Ok(blob) = blobs::get(&row.blob) else {
        Shown::delete(row.id)?;
        return Ok(None);
    };
    Shown {
        seen_at: Timestamp::now(),
        ..row
    }
    .update()?;
    Ok(Some(blob))
}

pub fn unpack(person: &str, message: &str, part: i32) -> Result<Blob> {
    let blob = mailbox::part(message, u32::try_from(part)?)?;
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

pub fn forget(person: &str) -> Result<()> {
    let own = Shown::query().filter(Shown::PERSON.eq(person.to_owned()));
    let_go(own.all()?)
}

fn let_go(rows: Vec<Shown>) -> Result<()> {
    for row in rows {
        blobs::release(&row.blob)?;
        Shown::delete(row.id)?;
    }
    Ok(())
}

pub fn sweep() -> Result<()> {
    let old = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() - KEPT_FOR);
    let_go(Shown::query().filter(Shown::SEEN_AT.lt(old)).all()?)
}
