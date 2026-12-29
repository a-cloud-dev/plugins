use acloud::db::statement;
use acloud::prelude::*;

use super::carry::{ERASED, PAUSES, far_of, lying, origins};
use super::end::{drop_rows, give_way, is_here};
use super::{Act, Done, Order, PATIENT, Sign};
use crate::connected::{self, hold};
use crate::store::{Turn, numbers};
use crate::tables::{FarFolder, FarLetter, NewFarFolder, NewFarLetter, Wish};

fn noted(id: i64, order: &Order, (validity, uid): (u32, u32)) -> Result<bool> {
    let folder = far_of(id, order.shelf)?;
    let is_same = |row: &FarFolder| !row.gone && row.validity == i64::from(validity);
    let Some(folder) = folder.filter(is_same) else {
        return Ok(false);
    };
    let known = FarLetter::query()
        .filter(FarLetter::FOLDER.eq(i64::from(folder.id)))
        .filter(FarLetter::UID.eq(i64::from(uid)));
    let Some(before) = FarLetter::find(order.row.into())? else {
        return Ok(false);
    };
    if known.first()?.is_some() {
        return Ok(true);
    }
    FarLetter::insert(NewFarLetter {
        folder: folder.id.into(),
        uid: uid.into(),
        letter: before.letter,
        print: before.print,
        seen: before.seen,
        flagged: before.flagged,
        answered: before.answered,
        gone: false,
    })
    .map(|_| true)
}

fn made(id: i64, order: &Order) -> Result<()> {
    let known = FarFolder::query()
        .filter(FarFolder::MAILBOX.eq(id))
        .filter(FarFolder::FAR.eq(order.target.clone()));
    if let Some(row) = known.order_by("id").all()?.into_iter().next_back() {
        return statement("UPDATE far_folder SET gone = false, whole = false WHERE id = $1")
            .bind(i64::from(row.id))
            .execute()
            .map(|_| ());
    }
    FarFolder::insert(NewFarFolder {
        mailbox: id,
        far: order.target.clone(),
        validity: 0,
        shelf: order.shelf,
        count: 0,
        next: 0,
        whole: false,
        looked: 0,
        stuck: 0,
        stuck_times: 0,
        gone: false,
    })
    .map(|_| ())
}

fn marked(order: &Order, sign: Sign, is: bool) -> Result<()> {
    let text = match sign {
        Sign::Seen => "UPDATE far_letter SET seen = $2 WHERE id = $1",
        Sign::Flagged => "UPDATE far_letter SET flagged = $2 WHERE id = $1",
    };
    statement(text)
        .bind(order.row)
        .bind(is)
        .execute()
        .map(|_| ())
}

pub(super) fn stumbled(wish: i64, version: i64, via: i64) -> Result<()> {
    let tries = statement(
        "UPDATE wish SET tries = tries + 1, via = $3 WHERE id = $1 AND version = $2 RETURNING tries",
    );
    let tries = tries.bind(wish).bind(version).bind(via);
    let Some((tries,)) = tries.one::<(i32,)>()? else {
        return Ok(());
    };
    let place = usize::try_from(tries - 1).unwrap_or(0);
    statement("UPDATE wish SET due_at = now() + $2 * interval '1 second' WHERE id = $1")
        .bind(wish)
        .bind(PAUSES[place.min(PAUSES.len() - 1)])
        .execute()?;
    if tries == PATIENT {
        let mailbox = Wish::find(wish.into())?.map_or(0, |wish| wish.mailbox);
        return acloud::live::changed(crate::hooks::boxes(&connected::owner(mailbox.into())));
    }
    Ok(())
}

fn left(order: &Order) -> Result<()> {
    drop_rows(&[order.row])?;
    let Some(wish) = Wish::find(order.wish.into())? else {
        return Ok(());
    };
    if lying(&wish)?.iter().any(|one| one.shelf == order.from) {
        return Ok(());
    }
    let done = |shelf: i64| if shelf == order.from { -shelf } else { shelf };
    let rest: Vec<i64> = origins(&wish).into_iter().map(done).collect();
    statement("UPDATE wish SET origins = $2 WHERE id = $1")
        .bind(order.wish)
        .bind(numbers(&rest))
        .execute()
        .map(|_| ())
}

fn went_on(order: &Order, via: i64) -> Result<()> {
    statement(
        "UPDATE wish SET due_at = now(), via = CASE WHEN $2 = $3 AND value <> 0 THEN 0 ELSE $2 END
         WHERE id = $1",
    )
    .bind(order.wish)
    .bind(via)
    .bind(ERASED)
    .execute()
    .map(|_| ())
}

pub fn carried(id: i64, round: i64, order: &Order, done: &Done) -> Result<bool> {
    hold(id, round)?;
    let turn = Turn::take(&connected::owner(id.into()))?;
    let is_seen = match done {
        Done::Moved(Some(new)) | Done::Copied(Some(new)) => noted(id, order, *new)?,
        Done::Moved(None) | Done::Copied(None) => false,
        _ => true,
    };
    match done {
        Done::Refused | Done::Renewed => stumbled(order.wish, order.version, order.via)?,
        Done::Broken => stumbled(order.wish, order.version, order.begun())?,
        Done::Missing => {
            left(order)?;
            went_on(order, order.via)?;
        }
        Done::Moved(_) => {
            left(order)?;
            went_on(order, order.shelf)?;
        }
        Done::Copied(_) if is_seen => went_on(order, order.shelf)?,
        Done::Copied(_) => {}
        Done::Well => well(&turn, id, order)?,
    }
    Ok(is_seen)
}

fn checked(turn: &Turn, order: &Order) -> Result<()> {
    let Some(wish) = Wish::find(order.wish.into())? else {
        return Ok(());
    };
    let is_same = wish.version == order.version;
    match is_same && wish.heir == 0 && !is_here(turn, &wish)? {
        true => give_way(turn, &wish, order.from),
        false => went_on(order, 0),
    }
}

fn well(turn: &Turn, id: i64, order: &Order) -> Result<()> {
    match order.act {
        Act::Erase => {
            left(order)?;
            went_on(order, order.twin.as_ref().map_or(ERASED, |_| order.via))
        }
        Act::Make => {
            made(id, order)?;
            went_on(order, order.via)
        }
        Act::Mark(sign, is) => {
            marked(order, sign, is)?;
            went_on(order, 0)
        }
        Act::Check => checked(turn, order),
        Act::Move => went_on(order, 0),
    }
}
