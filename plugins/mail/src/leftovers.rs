use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;

use crate::index;
use crate::jobs::{Mending, work};
use crate::tables::{Leftover, NewLeftover, Preference};

const AT_ONCE: i64 = 500;
const IN_FLIGHT: i64 = 3600;

const WORDS_OF_NOBODY: &str = "DELETE FROM searched WHERE id IN (
    SELECT id FROM searched WHERE person NOT IN (
        SELECT person FROM preference UNION SELECT person FROM ledger
        UNION SELECT person FROM address UNION SELECT person FROM shelf
        UNION SELECT person FROM letter UNION SELECT person FROM label
        UNION SELECT person FROM filter UNION SELECT person FROM writing)
    LIMIT $1)";

fn newest() -> Result<i64> {
    let found = statement("SELECT max(id) FROM letter").one::<(Option<i64>,)>()?;
    Ok(found.and_then(|(id,)| id).unwrap_or_default())
}

fn waiting() -> Result<Option<Leftover>> {
    let long_ago = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() - IN_FLIGHT);
    let row = Leftover::query().first()?;
    Ok(row.filter(|row| !row.done && row.noted_at < long_ago))
}

pub fn look() -> Result<()> {
    if Leftover::query().first()?.is_none() {
        Leftover::insert(NewLeftover {
            place: 0,
            last: newest()?,
            noted_at: Timestamp::now(),
            words: false,
            closing: false,
            done: false,
        })?;
    }
    match waiting()? {
        Some(_) => work::MEND.enqueue(&Mending {}),
        None => Ok(()),
    }
}

fn mend_words(row: Leftover) -> Result<()> {
    if Preference::query().first()?.is_none() {
        return Ok(());
    }
    let gone = statement(WORDS_OF_NOBODY).bind(AT_ONCE).execute()?;
    let words = i64::try_from(gone)? < AT_ONCE;
    Leftover { words, ..row }.update()?;
    work::MEND.enqueue(&Mending {})
}

fn without_a_mail(after: i64, last: i64) -> Result<Vec<String>> {
    let held = statement("SELECT id FROM letter WHERE id > $1 AND id <= $2")
        .bind(after)
        .bind(last)
        .rows::<(i64,)>()?;
    let held: BTreeSet<i64> = held.into_iter().map(|(id,)| id).collect();
    let lost = (after + 1..=last).filter(|id| !held.contains(id));
    Ok(lost.map(|id| id.to_string()).collect())
}

fn look_once_more(row: Leftover) -> Result<()> {
    let last = newest()?;
    if last <= row.last {
        return Ok(());
    }
    let noted_at = Timestamp::now();
    let closing = true;
    Leftover {
        last,
        noted_at,
        closing,
        ..row
    }
    .update()
    .map(drop)
}

pub fn mend() -> Result<()> {
    let Some(row) = waiting()? else {
        return Ok(());
    };
    if !row.words {
        return mend_words(row);
    }
    if row.place >= row.last {
        return match row.closing {
            true => Leftover { done: true, ..row }.update().map(drop),
            false => look_once_more(row),
        };
    }
    let place = row.last.min(row.place + AT_ONCE);
    index::forget(&without_a_mail(row.place, place)?)?;
    Leftover { place, ..row }.update()?;
    work::MEND.enqueue(&Mending {})
}
