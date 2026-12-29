mod carry;
mod delete;
mod end;
mod note;
mod order;

use acloud::db::statement;
use acloud::prelude::*;

use crate::connected;
use crate::store::{Turn, numbers};
use crate::undo::Undo;

pub use carry::next;
pub use delete::deleted;
pub use end::{forget_lost, resolve};
pub use note::carried;
pub use order::{Act, Done, Next, Order, Sign, Spot};

pub const PLACE: &str = "place";
pub const SEEN: &str = "seen";
pub const FLAGGED: &str = "flagged";
pub const PATIENT: i32 = 3;
const SOON: i64 = 5;
const PAUSE: i64 = 300;

fn mailbox(owner: &str) -> Result<Option<i64>> {
    Ok(connected::of(owner)?.map(|row| row.id.into()))
}

fn letters(ids: &[String]) -> String {
    let ids: Vec<i64> = ids.iter().filter_map(|id| id.parse().ok()).collect();
    numbers(&ids)
}

fn nudge(mailbox: i64, count: u64) -> Result<()> {
    if count == 0 {
        return Ok(());
    }
    statement(
        "UPDATE connected SET due_at = now() + $2 * interval '1 second' WHERE id =
           (SELECT id FROM connected WHERE id = $1 AND state = 'on' AND trouble = ''
              AND due_at > now() + $2 * interval '1 second'
              AND due_at <= now() + $3 * interval '1 second' FOR UPDATE SKIP LOCKED)",
    )
    .bind(mailbox)
    .bind(SOON)
    .bind(PAUSE)
    .execute()
    .map(|_| ())
}

pub fn placed(owner: &str, messages: &[String]) -> Result<()> {
    let Some(mailbox) = mailbox(owner)? else {
        return Ok(());
    };
    let known = statement(
        "UPDATE wish SET value = p.folder, version = version + 1, open = true, tries = 0,
           due_at = now(), origins = cast(cast(origins AS bigint[]) ||
             coalesce((SELECT cast('{' || string_agg(cast(f.shelf AS text), ',') || '}' AS bigint[])
             FROM far_letter l JOIN far_folder f ON f.id = l.folder
             WHERE f.mailbox = $1 AND l.letter = wish.letter AND NOT l.gone AND NOT f.gone),
             cast('{}' AS bigint[])) AS text)
         FROM slot p
         WHERE wish.mailbox = $1 AND wish.kind = 'place'
           AND (wish.heir <> 0 AND p.letter = wish.heir OR wish.open AND p.letter = wish.letter)
           AND p.letter = ANY(cast(cast($2 AS text) AS bigint[]))",
    );
    let known = known.bind(mailbox).bind(letters(messages)).execute()?;
    let new = statement(
        "INSERT INTO wish (mailbox, letter, kind, value, known, via, origins, heir, version, open, tries, due_at)
         SELECT f.mailbox, l.letter, 'place', max(p.folder), max(l.id), 0,
           '{' || coalesce(string_agg(DISTINCT cast(f.shelf AS text), ',')
             FILTER (WHERE NOT l.gone AND NOT f.gone), '') || '}', 0, 0, true, 0, now()
         FROM far_letter l JOIN far_folder f ON f.id = l.folder JOIN slot p ON p.letter = l.letter
         WHERE f.mailbox = $1 AND l.print <> ''
           AND l.letter = ANY(cast(cast($2 AS text) AS bigint[]))
         GROUP BY f.mailbox, l.letter
         ON CONFLICT (mailbox, letter, kind) DO UPDATE SET value = excluded.value,
           known = excluded.known, version = wish.version + 1, open = true, tries = 0, due_at = now(),
           origins = cast(cast(wish.origins AS bigint[]) || cast(excluded.origins AS bigint[]) AS text)",
    );
    let new = new.bind(mailbox).bind(letters(messages)).execute()?;
    nudge(mailbox, known + new)
}

fn marked(owner: &str, messages: &[String], sign: Sign) -> Result<()> {
    let Some(mailbox) = mailbox(owner)? else {
        return Ok(());
    };
    let count = statement(
        "INSERT INTO wish (mailbox, letter, kind, value, known, via, origins, heir, version, open, tries, due_at)
         SELECT f.mailbox, l.letter, $3,
           max(CASE WHEN CASE WHEN $3 = 'seen' THEN p.seen ELSE p.flagged END THEN 1 ELSE 0 END),
           max(l.id), 0, '{}', 0, 0, true, 0, now()
         FROM far_letter l JOIN far_folder f ON f.id = l.folder JOIN slot p ON p.letter = l.letter
         WHERE f.mailbox = $1 AND l.print <> ''
           AND l.letter = ANY(cast(cast($2 AS text) AS bigint[]))
         GROUP BY f.mailbox, l.letter
         ON CONFLICT (mailbox, letter, kind) DO UPDATE SET value = excluded.value,
           known = excluded.known, version = wish.version + 1, open = true, tries = 0, due_at = now()",
    );
    let count = count
        .bind(mailbox)
        .bind(letters(messages))
        .bind(sign.word())
        .execute()?;
    nudge(mailbox, count)
}

pub fn follow(owner: &str, deed: &Undo) -> Result<()> {
    if !connected::is_connected(owner) {
        return Ok(());
    }
    for one in &deed.moved {
        placed(owner, &one.messages)?;
    }
    for one in &deed.marked {
        if one.read.is_some() {
            marked(owner, &one.messages, Sign::Seen)?;
        }
        if one.starred.is_some() {
            marked(owner, &one.messages, Sign::Flagged)?;
        }
    }
    Ok(())
}

fn released(mailbox: i64, heirs: &str) -> Result<u64> {
    statement(
        "UPDATE wish SET value = 0, heir = 0, version = version + 1, open = true, tries = 0,
           due_at = now() WHERE mailbox = $1 AND heir <> 0
           AND heir = ANY(cast(cast($2 AS text) AS bigint[]))",
    )
    .bind(mailbox)
    .bind(heirs.to_owned())
    .execute()
}

pub fn sent(owner: &str, letter: i64) -> Result<()> {
    match mailbox(owner)? {
        Some(mailbox) => nudge(mailbox, released(mailbox, &numbers(&[letter]))?),
        None => Ok(()),
    }
}

pub fn replaced(owner: &str, drafts: i64, (old, new): (i64, i64)) -> Result<()> {
    let Some(mailbox) = mailbox(owner)? else {
        return Ok(());
    };
    let known = statement("UPDATE wish SET heir = $3 WHERE mailbox = $1 AND heir = $2")
        .bind(mailbox)
        .bind(old)
        .bind(new)
        .execute()?;
    if known > 0 || old == new {
        return Ok(());
    }
    statement(
        "INSERT INTO wish (mailbox, letter, kind, value, known, via, origins, heir, version, open, tries, due_at)
         SELECT f.mailbox, l.letter, 'place', $3, max(l.id), 0,
           '{' || string_agg(DISTINCT cast(f.shelf AS text), ',') || '}', $4, 0, false, 0, now()
         FROM far_letter l JOIN far_folder f ON f.id = l.folder
         WHERE f.mailbox = $1 AND l.letter = $2 AND l.print <> '' GROUP BY f.mailbox, l.letter
         ON CONFLICT (mailbox, letter, kind) DO UPDATE SET heir = excluded.heir",
    )
    .bind(mailbox)
    .bind(old)
    .bind(drafts)
    .bind(new)
    .execute()
    .map(|_| ())
}

pub fn is_due(mailbox: i64) -> Result<bool> {
    let found =
        statement("SELECT 1 FROM wish WHERE mailbox = $1 AND open AND due_at <= now() LIMIT 1");
    Ok(found.bind(mailbox).one::<(i32,)>()?.is_some())
}

pub fn is_meant_for(mailbox: i64, letter: i64, shelf: i64) -> Result<bool> {
    let found = statement(
        "SELECT 1 FROM wish WHERE mailbox = $1 AND letter = $2 AND kind = 'place' AND value = $3",
    );
    let found = found.bind(mailbox).bind(letter).bind(shelf);
    Ok(found.one::<(i32,)>()?.is_some())
}

pub fn is_wanted(shelf: i64) -> Result<bool> {
    let found = statement("SELECT 1 FROM wish WHERE kind = 'place' AND value = $1 LIMIT 1");
    Ok(found.bind(shelf).one::<(i32,)>()?.is_some())
}

pub fn stuck(owner: &str) -> Result<i64> {
    let Some(mailbox) = mailbox(owner)? else {
        return Ok(0);
    };
    let found = statement("SELECT count(*) FROM wish WHERE mailbox = $1 AND open AND tries >= $2");
    let found = found.bind(mailbox).bind(PATIENT).one::<(i64,)>()?;
    Ok(found.map_or(0, |(count,)| count))
}

pub fn try_again(owner: &str) -> Result<()> {
    let mailbox = mailbox(owner)?.ok_or_else(Error::not_found)?;
    let _turn = Turn::take(owner)?;
    let count = statement(
        "UPDATE wish SET tries = 0, due_at = now() WHERE mailbox = $1 AND open AND tries >= $2",
    );
    nudge(mailbox, count.bind(mailbox).bind(PATIENT).execute()?)
}

pub fn leave_it(owner: &str) -> Result<()> {
    let mailbox = mailbox(owner)?.ok_or_else(Error::not_found)?;
    let _turn = Turn::take(owner)?;
    statement("DELETE FROM wish WHERE mailbox = $1 AND open AND tries >= $2")
        .bind(mailbox)
        .bind(PATIENT)
        .execute()
        .map(|_| ())
}
