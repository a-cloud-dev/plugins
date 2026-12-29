use acloud::db::statement;
use acloud::prelude::*;

use super::{letters, mailbox, nudge, released};
use crate::store::{self, TRASH};

pub fn deleted(owner: &str, messages: &[String], shelf: i64) -> Result<()> {
    let Some(mailbox) = mailbox(owner)? else {
        return Ok(());
    };
    let gone = letters(messages);
    statement(
        "DELETE FROM wish WHERE mailbox = $1 AND kind <> 'place'
           AND letter = ANY(cast(cast($2 AS text) AS bigint[]))
           AND NOT EXISTS (SELECT 1 FROM letter k WHERE k.id = wish.letter)",
    )
    .bind(mailbox)
    .bind(gone.clone())
    .execute()?;
    let count = on_the_way(mailbox, &gone, shelf)?
        + lying_there(mailbox, &gone, shelf)?
        + lying_elsewhere(mailbox, &gone, store::of_kind(owner, TRASH)?.id.into())?;
    nudge(mailbox, count + released(mailbox, &gone)?)
}

fn on_the_way(mailbox: i64, gone: &str, shelf: i64) -> Result<u64> {
    let count = statement(
        "UPDATE wish SET value = 0, version = version + 1, tries = 0, due_at = now(),
           origins = cast(cast(origins AS bigint[]) || cast($3 AS bigint) AS text)
         WHERE mailbox = $1 AND kind = 'place' AND open AND value IN ($3, -2)
           AND letter = ANY(cast(cast($2 AS text) AS bigint[]))",
    );
    count
        .bind(mailbox)
        .bind(gone.to_owned())
        .bind(shelf)
        .execute()
}

fn lying_there(mailbox: i64, gone: &str, shelf: i64) -> Result<u64> {
    let count = statement(
        "INSERT INTO wish (mailbox, letter, kind, value, known, via, origins, heir, version, open, tries, due_at)
         SELECT f.mailbox, l.letter, 'place', 0, max(l.id), 0, '{' || max(f.shelf) || '}',
           0, 0, true, 0, now()
         FROM far_letter l JOIN far_folder f ON f.id = l.folder
         WHERE f.mailbox = $1 AND f.shelf = $3 AND l.print <> '' AND NOT l.gone AND NOT f.gone
           AND l.letter = ANY(cast(cast($2 AS text) AS bigint[]))
         GROUP BY f.mailbox, l.letter
         ON CONFLICT (mailbox, letter, kind) DO UPDATE SET value = 0, known = excluded.known,
           via = CASE WHEN wish.open AND wish.value = 0 THEN wish.via ELSE 0 END,
           origins = CASE WHEN wish.open AND wish.value = 0 THEN
             cast(cast(wish.origins AS bigint[]) || cast(excluded.origins AS bigint[]) AS text)
             ELSE excluded.origins END, version = wish.version + 1, open = true, tries = 0,
           due_at = now()",
    );
    count
        .bind(mailbox)
        .bind(gone.to_owned())
        .bind(shelf)
        .execute()
}

fn lying_elsewhere(mailbox: i64, gone: &str, trash: i64) -> Result<u64> {
    let count = statement(
        "INSERT INTO wish (mailbox, letter, kind, value, known, via, origins, heir, version, open, tries, due_at)
         SELECT f.mailbox, l.letter, 'place', cast($3 AS bigint), max(l.id), 0,
           '{' || string_agg(DISTINCT cast(f.shelf AS text), ',') || '}', 0, 0, true, 0, now()
         FROM far_letter l JOIN far_folder f ON f.id = l.folder
         WHERE f.mailbox = $1 AND l.print <> '' AND NOT l.gone AND NOT f.gone
           AND l.letter = ANY(cast(cast($2 AS text) AS bigint[]))
           AND NOT EXISTS (SELECT 1 FROM letter k WHERE k.id = l.letter)
           AND NOT EXISTS (SELECT 1 FROM wish w WHERE w.mailbox = $1 AND w.letter = l.letter
             AND w.kind = 'place' AND w.open AND w.value = 0)
         GROUP BY f.mailbox, l.letter
         ON CONFLICT (mailbox, letter, kind) DO UPDATE SET value = excluded.value,
           known = excluded.known, via = 0, origins = excluded.origins,
           version = wish.version + 1, open = true, tries = 0, due_at = now()",
    );
    count
        .bind(mailbox)
        .bind(gone.to_owned())
        .bind(trash)
        .execute()
}
