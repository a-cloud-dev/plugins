use acloud::db::statement;
use acloud::prelude::*;

use super::carry::{Decision, ERASED, decide, is_looked_at, is_original, lying};
use super::end::{give_way, is_here};
use super::{FLAGGED, PATIENT, PLACE, mailbox, nudge};
use crate::store::{self, Chosen, Marks, Turn, numbers};
use crate::tables::Wish;

fn stuck(mailbox: i64) -> Result<Vec<Wish>> {
    let all = Wish::query().filter(Wish::MAILBOX.eq(mailbox));
    let all = all.filter(Wish::OPEN.eq(true));
    all.filter(Wish::TRIES.ge(PATIENT)).order_by("id").all()
}

pub fn try_again(owner: &str) -> Result<()> {
    let mailbox = mailbox(owner)?.ok_or_else(Error::not_found)?;
    let turn = Turn::take(owner)?;
    let mut lost = Vec::new();
    for wish in stuck(mailbox)?.iter().filter(|wish| wish.kind == PLACE) {
        if let Decision::Unsure(shelf) = decide(&turn, wish)?
            && is_looked_at(wish, shelf)?
        {
            lost.push(wish.id.into());
        }
    }
    let count = statement(
        "UPDATE wish SET tries = 0, due_at = now(),
           via = CASE WHEN id = ANY(cast(cast($3 AS text) AS bigint[])) THEN 0 ELSE via END
         WHERE mailbox = $1 AND open AND tries >= $2",
    );
    let count = count.bind(mailbox).bind(PATIENT).bind(numbers(&lost));
    nudge(mailbox, count.execute()?)
}

pub fn leave_it(owner: &str) -> Result<()> {
    let mailbox = mailbox(owner)?.ok_or_else(Error::not_found)?;
    let turn = Turn::take(owner)?;
    let mut begun = 0;
    for wish in stuck(mailbox)? {
        match wish.kind.as_str() {
            PLACE => begun += u64::from(put_back(&turn, &wish)?),
            _ => as_there(&turn, &wish)?,
        }
    }
    nudge(mailbox, begun)
}

fn as_there(turn: &Turn, wish: &Wish) -> Result<()> {
    if let Some(one) = lying(wish)?.first() {
        let marks = match wish.kind == FLAGGED {
            true => Marks {
                flagged: Some(one.flagged),
                ..Marks::default()
            },
            false => Marks {
                seen: Some(one.seen),
                ..Marks::default()
            },
        };
        store::mark(turn, &Chosen::Letters(&[wish.letter]), &marks)?;
    }
    Wish::delete(wish.id).map(|_| ())
}

fn put_back(turn: &Turn, wish: &Wish) -> Result<bool> {
    let lying = lying(wish)?;
    let original = lying.iter().find(|one| is_original(wish, one));
    let Some(shelf) = original.or(lying.first()).map(|one| one.shelf) else {
        return Wish::delete(wish.id).map(|_| false);
    };
    let is_second = wish.via == ERASED && wish.value != 0;
    let is_begun = wish.via != 0 || wish.value == 0;
    if is_second || !is_begun {
        return give_way(turn, wish, shelf).map(|()| false);
    }
    if is_here(turn, wish)? {
        store::move_letters(turn, &[wish.letter], shelf)?;
    }
    statement(
        "UPDATE wish SET value = $2, via = $3, heir = 0, tries = 0, version = version + 1,
           due_at = now() WHERE id = $1",
    )
    .bind(i64::from(wish.id))
    .bind(shelf)
    .bind(if [0, shelf].contains(&wish.via) {
        ERASED
    } else {
        wish.via
    })
    .execute()
    .map(|_| true)
}
