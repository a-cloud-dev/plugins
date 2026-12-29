use acloud::db::{attempt, statement};
use acloud::log;
use acloud::prelude::*;

use super::queue::hold;
use super::{At, folders, owner};
use crate::office;
use crate::posting;
use crate::sorting;
use crate::store::{self, Chosen, INBOX, Marks, Placed, Turn, numbers};
use crate::tables::{Connected, FarFolder, FarLetter, NewFarLetter};
use crate::wire::raw_of;
use crate::wishes;

const MOST_MISSING: i64 = 5000;
const MOST_STUMBLES: i32 = 3;
const AT_ONCE: i64 = 200;

#[data]
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Signs {
    pub seen: bool,
    pub flagged: bool,
    pub answered: bool,
}

#[data]
pub struct Brought {
    pub uid: u32,
    pub print: String,
    pub signs: Signs,
    pub at: i64,
    pub pieces: Vec<String>,
    pub last: String,
}

#[data]
pub struct Window {
    pub first: u32,
    pub last: u32,
    pub uids: Vec<u32>,
    pub is_sure: bool,
}

pub fn compare(at: &At, window: &Window) -> Result<Vec<i64>> {
    hold(at.id, at.round)?;
    let uids: Vec<i64> = window.uids.iter().copied().map(i64::from).collect();
    let uids = numbers(&uids);
    if window.is_sure {
        statement(
            "UPDATE far_letter SET gone = NOT gone WHERE folder = $1 AND uid BETWEEN $2 AND $3
             AND gone = (uid = ANY(cast(cast($4 AS text) AS bigint[])))",
        )
        .bind(at.folder)
        .bind(i64::from(window.first))
        .bind(i64::from(window.last))
        .bind(uids.clone())
        .execute()?;
    }
    let missing = statement(
        "SELECT u FROM unnest(cast(cast($2 AS text) AS bigint[])) u WHERE NOT EXISTS
           (SELECT 1 FROM far_letter WHERE folder = $1 AND uid = u) ORDER BY u DESC LIMIT $3",
    )
    .bind(at.folder)
    .bind(uids)
    .bind(MOST_MISSING)
    .rows::<(i64,)>()?;
    Ok(missing.into_iter().map(|(uid,)| uid).collect())
}

fn note(at: &At, uid: u32, letter: i64, print: &str, signs: Signs) -> Result<()> {
    FarLetter::insert(NewFarLetter {
        folder: at.folder,
        uid: uid.into(),
        letter,
        print: print.to_owned(),
        seen: signs.seen,
        flagged: signs.flagged,
        answered: signs.answered,
        gone: false,
    })
    .map(|_| ())
}

fn is_known(at: &At, uid: u32) -> Result<bool> {
    let found = FarLetter::query()
        .filter(FarLetter::FOLDER.eq(at.folder))
        .filter(FarLetter::UID.eq(i64::from(uid)));
    Ok(found.first()?.is_some())
}

pub fn skip(at: &At, uids: &[u32]) -> Result<()> {
    hold(at.id, at.round)?;
    uids.iter().try_for_each(|uid| pass_over(at, *uid))
}

fn pass_over(at: &At, uid: u32) -> Result<()> {
    let nothing = Signs {
        seen: true,
        flagged: false,
        answered: false,
    };
    match is_known(at, uid)? {
        true => Ok(()),
        false => note(at, uid, 0, "", nothing),
    }
}

pub fn stumble(at: &At, uid: u32) -> Result<()> {
    hold(at.id, at.round)?;
    let times = statement(
        "UPDATE far_folder SET stuck = $2,
           stuck_times = CASE WHEN stuck = $2 THEN stuck_times + 1 ELSE 1 END
         WHERE id = $1 RETURNING stuck_times",
    )
    .bind(at.folder)
    .bind(i64::from(uid))
    .one::<(i32,)>()?;
    match times.is_some_and(|(times,)| times >= MOST_STUMBLES) {
        true => pass_over(at, uid),
        false => Ok(()),
    }
}

struct Earlier {
    letter: i64,
    is_same_folder: bool,
    is_kept: bool,
}

fn earlier(folder: &FarFolder, print: &str) -> Result<Vec<Earlier>> {
    let found = statement(
        "SELECT l.letter, f.far = $3, EXISTS (SELECT 1 FROM letter k WHERE k.id = l.letter)
         FROM far_letter l JOIN far_folder f ON f.id = l.folder
         WHERE f.mailbox = $1 AND l.print = $2",
    )
    .bind(folder.mailbox)
    .bind(print.to_owned())
    .bind(folder.far.clone())
    .rows::<(i64, bool, bool)>()?;
    let found = found.into_iter();
    let found = found.map(|(letter, is_same_folder, is_kept)| Earlier {
        letter,
        is_same_folder,
        is_kept,
    });
    Ok(found.collect())
}

pub fn lies_in_sent(letter: i64) -> Result<bool> {
    let found = statement(
        "SELECT 1 FROM far_letter l JOIN far_folder f ON f.id = l.folder
         JOIN shelf s ON s.id = f.shelf WHERE l.letter = $1 AND s.kind = $2 AND NOT l.gone LIMIT 1",
    )
    .bind(letter)
    .bind(store::SENT.to_owned())
    .one::<(i32,)>()?;
    Ok(found.is_some())
}

fn keep(turn: &Turn, row: &Connected, shelf: &Place, one: &Brought) -> Result<Option<i64>> {
    let last = raw_of(&one.last).ok_or_else(|| Error::invalid("broken bytes"))?;
    let blob = office::joined(&one.pieces, &last)?;
    let arrived = match store::prepare(blob) {
        Ok(arrived) => arrived,
        Err(error) => {
            log::info!("a mail of a connected mailbox cannot be read: {error}");
            return Ok(None);
        }
    };
    let envelope = arrived.shape.envelope.as_deref();
    if shelf.kind == store::SENT
        && let Some(name) = envelope.and_then(|envelope| envelope.id.as_deref())
        && let Some(letter) = posting::found(row.id.into(), name)?
    {
        return Ok(Some(letter));
    }
    let placed = Placed {
        folder: shelf.id,
        at: Some(Timestamp::from_unix_seconds(one.at)),
        seen: one.signs.seen,
        flagged: one.signs.flagged,
        answered: one.signs.answered,
        draft: shelf.kind == store::DRAFTS,
        ..Placed::default()
    };
    let added = match attempt(|| store::add(turn, &arrived, &placed)) {
        Err(error) if error.kind() == acloud::ErrorKind::Invalid => {
            log::info!("a mail of a connected mailbox cannot be kept: {error}");
            None
        }
        added => added?,
    };
    if let Some(added) = &added
        && row.copied
        && shelf.kind == INBOX
        && !one.signs.seen
    {
        sorting::arrived(&turn.person, added)?;
    }
    Ok(added.map(|added| added.letter))
}

struct Place {
    id: i64,
    kind: String,
}

fn place(
    turn: &Turn,
    row: &Connected,
    (at, folder, shelf): (&At, &FarFolder, &Place),
    one: &Brought,
) -> Result<()> {
    let before = earlier(folder, &one.print)?;
    let kept = before.iter().find(|one| one.is_kept);
    let letter = match (kept, before.first()) {
        (Some(kept), _) => {
            if !before.iter().any(|one| one.is_same_folder) {
                store::link(turn, kept.letter, shelf.id)?;
            }
            Some(kept.letter)
        }
        (None, Some(gone)) => Some(gone.letter),
        (None, None) => keep(turn, row, shelf, one)?,
    };
    match letter {
        Some(letter) => note(at, one.uid, letter, &one.print, one.signs),
        None => pass_over(at, one.uid),
    }
}

pub fn bring(at: &At, mails: &[Brought]) -> Result<()> {
    let row = hold(at.id, at.round)?;
    let folder = FarFolder::find(at.folder.into())?.ok_or_else(Error::not_found)?;
    let turn = Turn::take(&owner(row.id))?;
    let shelf = store::find(&turn.person, folder.shelf)?;
    let shelf = Place {
        id: shelf.id.into(),
        kind: shelf.kind,
    };
    for one in mails {
        if !is_known(at, one.uid)? {
            place(&turn, &row, (at, &folder, &shelf), one)?;
        }
        one.pieces.iter().try_for_each(|id| store::let_go(id))?;
    }
    Ok(())
}

type Change = (fn(&Signs) -> bool, fn(bool) -> Marks);

const CHANGES: [Change; 3] = [
    (
        |signs| signs.seen,
        |is| Marks {
            seen: Some(is),
            ..Marks::default()
        },
    ),
    (
        |signs| signs.flagged,
        |is| Marks {
            flagged: Some(is),
            ..Marks::default()
        },
    ),
    (
        |signs| signs.answered,
        |is| Marks {
            answered: Some(is),
            ..Marks::default()
        },
    ),
];

pub fn flags(at: &At, found: &[(u32, Signs)]) -> Result<()> {
    let row = hold(at.id, at.round)?;
    let uids: Vec<i64> = found.iter().map(|(uid, _)| i64::from(*uid)).collect();
    let known = statement(
        "SELECT uid, letter, seen, flagged, answered FROM far_letter
         WHERE folder = $1 AND print <> '' AND uid = ANY(cast(cast($2 AS text) AS bigint[]))",
    )
    .bind(at.folder)
    .bind(numbers(&uids))
    .rows::<(i64, i64, bool, bool, bool)>()?;
    let changed = known
        .into_iter()
        .filter_map(|(uid, letter, seen, flagged, answered)| {
            let before = Signs {
                seen,
                flagged,
                answered,
            };
            let mut found = found.iter().filter(|(one, _)| i64::from(*one) == uid);
            let now = found.next()?.1;
            (now != before).then_some((uid, letter, before, now))
        });
    let changed: Vec<(i64, i64, Signs, Signs)> = changed.collect();
    if changed.is_empty() {
        return Ok(());
    }
    let turn = Turn::take(&owner(row.id))?;
    for (sign, marks) in CHANGES {
        for is in [true, false] {
            let some = changed
                .iter()
                .filter(|(_, _, before, now)| sign(before) != is && sign(now) == is);
            let some: Vec<i64> = some.map(|(_, letter, ..)| *letter).collect();
            if !some.is_empty() {
                store::mark(&turn, &Chosen::Letters(&some), &marks(is))?;
            }
        }
    }
    for (uid, _, _, now) in changed {
        statement(
            "UPDATE far_letter SET seen = $3, flagged = $4, answered = $5
             WHERE folder = $1 AND uid = $2",
        )
        .bind(at.folder)
        .bind(uid)
        .bind(now.seen)
        .bind(now.flagged)
        .bind(now.answered)
        .execute()?;
    }
    Ok(())
}

pub fn tidy(id: i64, round: i64) -> Result<bool> {
    hold(id, round)?;
    let some = statement(
        "SELECT l.id, l.letter, f.shelf, EXISTS (SELECT 1 FROM far_letter o
             JOIN far_folder g ON g.id = o.folder WHERE o.letter = l.letter AND l.letter <> 0
             AND g.mailbox = f.mailbox AND NOT o.gone AND NOT g.gone)
         FROM far_letter l JOIN far_folder f ON f.id = l.folder
         WHERE f.mailbox = $1 AND (l.gone OR f.gone) AND NOT EXISTS (SELECT 1 FROM wish w
             WHERE w.mailbox = $1 AND w.letter = l.letter AND w.kind = 'place' AND w.open
             AND w.via <> 0 AND w.tries < 3) ORDER BY l.id LIMIT $2",
    )
    .bind(id)
    .bind(AT_ONCE)
    .rows::<(i64, i64, i64, bool)>()?;
    if some.is_empty() {
        let is_gone = FarFolder::query().filter(FarFolder::MAILBOX.eq(id));
        if is_gone.filter(FarFolder::GONE.eq(true)).first()?.is_some() {
            folders::drop_empty(id)?;
        }
        wishes::forget_lost(id)?;
        return Ok(false);
    }
    let turn = Turn::take(&owner(id.into()))?;
    let mut over = Vec::new();
    for (_, letter, shelf, is_elsewhere) in &some {
        match is_elsewhere {
            true if !is_still_at(id, *letter, *shelf)?
                && !wishes::is_meant_for(id, *letter, *shelf)? =>
            {
                store::unlink(&turn, &[*letter], *shelf)?;
            }
            true => {}
            false => over.push(*letter),
        }
    }
    store::remove(&turn, &over)?;
    let over: Vec<String> = over.iter().map(i64::to_string).collect();
    crate::index::forget(&over)?;
    let ids: Vec<i64> = some.iter().map(|(id, ..)| *id).collect();
    statement("DELETE FROM far_letter WHERE id = ANY(cast(cast($1 AS text) AS bigint[]))")
        .bind(numbers(&ids))
        .execute()?;
    Ok(true)
}

fn is_still_at(mailbox: i64, letter: i64, shelf: i64) -> Result<bool> {
    let found = statement(
        "SELECT 1 FROM far_letter l JOIN far_folder f ON f.id = l.folder
         WHERE f.mailbox = $1 AND l.letter = $2 AND f.shelf = $3 AND NOT l.gone AND NOT f.gone",
    );
    let found = found.bind(mailbox).bind(letter).bind(shelf);
    Ok(found.one::<(i32,)>()?.is_some())
}

pub fn counted(mailbox: i64) -> Result<(i64, i64)> {
    let found = statement(
        "SELECT count(*), count(*) FILTER (WHERE l.print = '') FROM far_letter l
         JOIN far_folder f ON f.id = l.folder WHERE f.mailbox = $1",
    );
    Ok(found.bind(mailbox).one::<(i64, i64)>()?.unwrap_or_default())
}
