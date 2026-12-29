use acloud::db::statement;
use acloud::prelude::*;

use super::carry::{Decision, decide, finish, is_looked_at};
use super::leave::returned;
use super::note::stumbled;
use super::{Order, PATIENT};
use crate::connected::{self, hold};
use crate::store::{self, Turn, numbers};
use crate::tables::Wish;

const AT_ONCE: i64 = 200;

pub(super) fn is_here(turn: &Turn, wish: &Wish) -> Result<bool> {
    Ok(!store::rows(&turn.person, &[wish.letter], false)?.is_empty())
}

pub(super) fn give_way(turn: &Turn, wish: &Wish, shelf: i64) -> Result<()> {
    if !is_here(turn, wish)? {
        statement(
            "UPDATE far_folder SET whole = false WHERE mailbox = $1
               AND id IN (SELECT folder FROM far_letter WHERE letter = $2)",
        )
        .bind(wish.mailbox)
        .bind(wish.letter)
        .execute()?;
        statement(
            "DELETE FROM far_letter WHERE letter = $2
               AND folder IN (SELECT id FROM far_folder WHERE mailbox = $1)",
        )
        .bind(wish.mailbox)
        .bind(wish.letter)
        .execute()?;
    } else {
        store::move_letters(turn, &[wish.letter], shelf)?;
    }
    Wish::delete(wish.id).map(|_| ())
}

pub fn resolve(id: i64, round: i64, after: i64, is_full: bool) -> Result<Option<i64>> {
    hold(id, round)?;
    let some = statement(
        "SELECT id FROM wish WHERE mailbox = $1 AND kind = 'place' AND open AND id > $2
         ORDER BY id LIMIT $3",
    );
    let some = some.bind(id).bind(after).bind(AT_ONCE);
    let some: Vec<(i64,)> = some.rows()?;
    if some.is_empty() {
        return Ok(None);
    }
    let turn = Turn::take(&connected::owner(id.into()))?;
    for (id,) in &some {
        let Some(wish) = &Wish::find((*id).into())? else {
            continue;
        };
        match decide(&turn, wish)? {
            Decision::Done => finish(wish)?,
            Decision::GiveWay(shelf) => give_way(&turn, wish, shelf)?,
            Decision::Wait if is_full && wish.via != 0 && wish.tries < PATIENT => {
                statement("UPDATE wish SET tries = tries + 1 WHERE id = $1")
                    .bind(i64::from(wish.id))
                    .execute()?;
            }
            Decision::Order(order) => looked(wish, &order)?,
            Decision::Unsure(shelf) => missed(wish, shelf, is_full)?,
            Decision::Back => returned(&turn, wish, is_full)?,
            Decision::Wait => {}
        }
    }
    Ok(some.last().map(|(id,)| *id))
}

fn missed(wish: &Wish, shelf: i64, is_full: bool) -> Result<()> {
    let is_read = is_looked_at(wish, shelf)?;
    let via = match is_read && wish.tries + 1 < PATIENT {
        true => 0,
        false => wish.via,
    };
    match wish.tries < PATIENT && (is_full || is_read) {
        true => stumbled(wish.id.into(), wish.version, via),
        false => Ok(()),
    }
}

fn looked(wish: &Wish, order: &Order) -> Result<()> {
    let is_new = order.row > wish.known;
    let is_news = is_new && wish.tries < PATIENT || wish.via != 0 && wish.tries == 0;
    statement(
        "UPDATE wish SET known = greatest(known, $2),
           due_at = CASE WHEN $3 THEN now() ELSE due_at END WHERE id = $1",
    )
    .bind(order.wish)
    .bind(if order.twin.is_some() { 0 } else { order.row })
    .bind(is_news)
    .execute()
    .map(|_| ())
}

pub fn folder_was_read(mailbox: i64, folder: i64) -> Result<()> {
    statement(
        "UPDATE wish SET due_at = now() FROM far_folder f
         WHERE f.id = $2 AND NOT f.whole AND wish.mailbox = $1 AND wish.kind = 'place'
           AND wish.open AND wish.via = f.shelf AND wish.tries < $3",
    )
    .bind(mailbox)
    .bind(folder)
    .bind(PATIENT)
    .execute()
    .map(|_| ())
}

pub fn forget_lost(mailbox: i64) -> Result<()> {
    statement(
        "DELETE FROM wish WHERE mailbox = $1 AND NOT EXISTS (SELECT 1 FROM far_letter l
           JOIN far_folder f ON f.id = l.folder WHERE f.mailbox = $1 AND l.letter = wish.letter)",
    )
    .bind(mailbox)
    .execute()
    .map(|_| ())
}

pub(super) fn drop_rows(rows: &[i64]) -> Result<()> {
    statement(
        "UPDATE far_letter SET gone = true
         WHERE id = ANY(cast(cast($1 AS text) AS bigint[]))",
    )
    .bind(numbers(rows))
    .execute()
    .map(|_| ())
}
