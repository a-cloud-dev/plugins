use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;

use super::{FILED, TAKEN, UNSURE, let_go, settling, soon};
use crate::connected::{self, hold};
use crate::store;
use crate::tables::Posting;

const PAUSE: i64 = 120;
const MOST_COPIES: i32 = 4;

pub fn unfiled(id: i64, round: i64) -> Result<Vec<i64>> {
    hold(id, round)?;
    let due = statement(
        "SELECT id FROM posting WHERE mailbox = $1 AND state = 'taken' AND due_at <= now()
           AND tries < $2 ORDER BY id LIMIT 20",
    );
    let due = due.bind(id).bind(MOST_COPIES).rows::<(i64,)>()?;
    Ok(due.into_iter().map(|(posting,)| posting).collect())
}

fn letter_of(id: i64, posting: i64) -> Result<Option<Blob>> {
    let one = Posting::find(posting.into())?;
    let Some(one) = one.filter(|one| one.mailbox == id && one.state == TAKEN) else {
        return Ok(None);
    };
    let held = store::contents(&connected::owner(id.into()), &[one.letter])?;
    if held.is_empty() {
        let_go(&one)?;
    }
    held.first().map(|held| blobs::get(&held.blob)).transpose()
}

pub fn file(id: i64, round: i64, posting: i64) -> Result<Option<u64>> {
    hold(id, round)?;
    let blob = letter_of(id, posting)?;
    statement("UPDATE posting SET tries = tries + 1, due_at = $2 WHERE id = $1")
        .bind(posting)
        .bind(soon(PAUSE))
        .execute()?;
    Ok(blob.map(|blob| blob.size))
}

pub fn copy_of(id: i64, round: i64, posting: i64, start: u64, size: u32) -> Result<Vec<u8>> {
    hold(id, round)?;
    let blob = letter_of(id, posting)?.ok_or_else(Error::not_found)?;
    blob.read(start, size)
}

pub fn filed(id: i64, round: i64, posting: i64) -> Result<()> {
    hold(id, round)?;
    statement("UPDATE posting SET state = $3 WHERE id = $1 AND mailbox = $2 AND state = 'taken'")
        .bind(posting)
        .bind(id)
        .bind(FILED.to_owned())
        .execute()
        .map(|_| ())
}

pub fn found(mailbox: i64, name: &str) -> Result<Option<i64>> {
    let one = Posting::query()
        .filter(Posting::MAILBOX.eq(mailbox))
        .filter(Posting::NAME.eq(name.to_owned()))
        .first()?;
    let Some(one) = one else {
        return Ok(None);
    };
    if [UNSURE, TAKEN, FILED].contains(&one.state.as_str()) {
        settling::went(&one)?;
        let_go(&one)?;
    }
    Ok(Some(one.letter))
}
