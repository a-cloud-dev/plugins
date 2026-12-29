use acloud::db::statement;
use acloud::prelude::*;

use super::end::{drop_rows, give_way};
use super::{Act, Done, FLAGGED, Next, Order, PLACE, SEEN, Sign};
use crate::connected::{self, hold};
use crate::store::{self, DRAFTS, INBOX, JUNK, TRASH, Turn};
use crate::tables::{FarFolder, FarLetter, NewFarFolder, NewFarLetter, Wish};

const PAUSES: [i64; 4] = [300, 900, 3600, 21_600];
const AT_ONCE: usize = 100;
const ERASED: i64 = -1;

struct Lying {
    row: i64,
    uid: i64,
    seen: bool,
    flagged: bool,
    far: String,
    validity: i64,
    shelf: i64,
    kind: String,
}

pub(super) enum Decision {
    Order(Order),
    Done,
    GiveWay(i64),
    Wait,
}

type Found = (i64, i64, bool, bool, String, i64, i64, String);

fn lying(wish: &Wish) -> Result<Vec<Lying>> {
    let found = statement(
        "SELECT l.id, l.uid, l.seen, l.flagged, f.far, f.validity, f.shelf, s.kind
         FROM far_letter l JOIN far_folder f ON f.id = l.folder JOIN shelf s ON s.id = f.shelf
         WHERE f.mailbox = $1 AND l.letter = $2 AND l.print <> '' AND NOT l.gone AND NOT f.gone
         ORDER BY l.id",
    )
    .bind(wish.mailbox)
    .bind(wish.letter)
    .rows::<Found>()?;
    let found = found.into_iter();
    let found = found.map(
        |(row, uid, seen, flagged, far, validity, shelf, kind)| Lying {
            row,
            uid,
            seen,
            flagged,
            far,
            validity,
            shelf,
            kind,
        },
    );
    Ok(found.collect())
}

fn origins(wish: &Wish) -> Result<Vec<i64>> {
    let found = statement(
        "SELECT DISTINCT f.shelf FROM far_letter l JOIN far_folder f ON f.id = l.folder
         WHERE f.mailbox = $1 AND l.letter = $2 AND l.id <= $3",
    );
    let found = found.bind(wish.mailbox).bind(wish.letter).bind(wish.known);
    let found = found.rows::<(i64,)>()?;
    Ok(found.into_iter().map(|(shelf,)| shelf).collect())
}

fn order(wish: &Wish, one: &Lying, act: Act) -> Result<Decision> {
    let number = |value: i64| u32::try_from(value).map_err(|_| Error::invalid("a broken number"));
    Ok(Decision::Order(Order {
        wish: wish.id.into(),
        version: wish.version,
        act,
        row: one.row,
        uid: number(one.uid)?,
        far: one.far.clone(),
        validity: number(one.validity)?,
        target: String::new(),
        shelf: 0,
        via: wish.via,
    }))
}

fn far_of(mailbox: i64, shelf: i64) -> Result<Option<FarFolder>> {
    let all = FarFolder::query()
        .filter(FarFolder::MAILBOX.eq(mailbox))
        .filter(FarFolder::SHELF.eq(shelf));
    let all = all.order_by("id").all()?;
    let live = all.iter().rposition(|row| !row.gone);
    Ok(live
        .or(all.len().checked_sub(1))
        .and_then(|place| all.into_iter().nth(place)))
}

fn new_name(mailbox: i64, shelf: &str) -> Result<String> {
    let all = FarFolder::query().filter(FarFolder::MAILBOX.eq(mailbox));
    let all = all.filter(FarFolder::GONE.eq(false)).all()?;
    let mut others = all.iter().filter_map(|row| {
        let is_inbox = row.far.eq_ignore_ascii_case(INBOX);
        (!is_inbox).then_some(row.far.as_str())
    });
    let start = others.next().and_then(|far| {
        let end = INBOX.len();
        let is_below = far.get(..end)?.eq_ignore_ascii_case(INBOX);
        let sign = far
            .get(end..)?
            .chars()
            .next()
            .filter(|sign| "./".contains(*sign))?;
        is_below.then(|| format!("{}{sign}", &far[..end]))
    });
    let start = start.filter(|start| others.all(|far| far.starts_with(start.as_str())));
    Ok(format!("{}{shelf}", start.unwrap_or_default()))
}

fn moving(turn: &Turn, wish: &Wish, one: &Lying, shelf: i64) -> Result<Decision> {
    let known = far_of(wish.mailbox, shelf)?;
    let is_there = known.as_ref().is_some_and(|row| !row.gone);
    let target = match known {
        Some(row) => row.far,
        None => new_name(wish.mailbox, &store::find(&turn.person, shelf)?.name)?,
    };
    let act = if is_there { Act::Move } else { Act::Make };
    let Decision::Order(order) = order(wish, one, act)? else {
        return Ok(Decision::Wait);
    };
    Ok(Decision::Order(Order {
        target,
        shelf,
        ..order
    }))
}

fn mark(wish: &Wish, sign: Sign) -> Result<Decision> {
    let is = wish.value != 0;
    let lying = lying(wish)?;
    let other = lying.iter().find(|one| {
        let has = match sign {
            Sign::Seen => one.seen,
            Sign::Flagged => one.flagged,
        };
        has != is
    });
    match (other, lying.first()) {
        (Some(one), _) => order(wish, one, Act::Mark(sign, is)),
        (None, Some(one)) if wish.via != 0 => order(wish, one, Act::Mark(sign, is)),
        (None, Some(_)) => Ok(Decision::Done),
        (None, None) => Ok(Decision::Wait),
    }
}

fn place(turn: &Turn, wish: &Wish) -> Result<Decision> {
    let lying = lying(wish)?;
    let origins = origins(wish)?;
    let is_ours = |one: &&Lying| {
        one.row <= wish.known
            || one.shelf == wish.value
            || one.shelf == wish.via
            || origins.contains(&one.shelf)
    };
    let there = lying.iter().find(|one| one.shelf == wish.value);
    let away = lying
        .iter()
        .find(|one| is_ours(one) && one.shelf != wish.value);
    match (away, there) {
        (Some(one), _) if wish.value == 0 => {
            let is_last = [TRASH, JUNK, DRAFTS].contains(&one.kind.as_str());
            match is_last {
                true => order(wish, one, Act::Erase),
                false => {
                    let trash = store::of_kind(&turn.person, TRASH)?.id.into();
                    moving(turn, wish, one, trash)
                }
            }
        }
        (Some(one), Some(there)) if there.row > wish.known && wish.via == wish.value => {
            order(wish, one, Act::Erase)
        }
        (Some(one), _) => moving(turn, wish, one, wish.value),
        (None, Some(one)) if wish.via != 0 && wish.via != wish.value => {
            order(wish, one, Act::Check)
        }
        (None, Some(_)) => Ok(Decision::Done),
        (None, None) => Ok(match lying.last() {
            Some(other) => Decision::GiveWay(other.shelf),
            None if wish.via == ERASED => Decision::Done,
            None => Decision::Wait,
        }),
    }
}

pub(super) fn decide(turn: &Turn, wish: &Wish) -> Result<Decision> {
    match wish.kind.as_str() {
        PLACE => place(turn, wish),
        SEEN => mark(wish, Sign::Seen),
        FLAGGED => mark(wish, Sign::Flagged),
        _ => Err(Error::invalid("an unknown wish")),
    }
}

pub(super) fn finish(wish: &Wish) -> Result<()> {
    if wish.heir == 0 {
        return Wish::delete(wish.id).map(|_| ());
    }
    statement("UPDATE wish SET open = false, via = 0, tries = 0 WHERE id = $1")
        .bind(i64::from(wish.id))
        .execute()
        .map(|_| ())
}

fn due(mailbox: i64) -> Result<Option<Wish>> {
    let found = statement(
        "UPDATE wish SET due_at = now() + $2 * interval '1 second' WHERE id =
           (SELECT id FROM wish WHERE mailbox = $1 AND open AND due_at <= now()
            ORDER BY due_at, id LIMIT 1) RETURNING id",
    );
    let found = found.bind(mailbox).bind(PAUSES[0]).one::<(i64,)>()?;
    found.map_or(Ok(None), |(id,)| Wish::find(id.into()))
}

pub fn next(id: i64, round: i64) -> Result<Next> {
    hold(id, round)?;
    let turn = Turn::take(&connected::owner(id.into()))?;
    for _ in 0..AT_ONCE {
        let Some(wish) = due(id)? else {
            return Ok(Next::Nothing);
        };
        match decide(&turn, &wish)? {
            Decision::Done => finish(&wish)?,
            Decision::GiveWay(shelf) => give_way(&turn, &wish, shelf)?,
            Decision::Wait => {}
            Decision::Order(order) => {
                let via = match order.act {
                    Act::Mark(..) => 1,
                    Act::Move => order.shelf,
                    Act::Erase | Act::Check | Act::Make => wish.via,
                };
                statement("UPDATE wish SET via = $2 WHERE id = $1")
                    .bind(order.wish)
                    .bind(via)
                    .execute()?;
                return Ok(Next::Order(order));
            }
        }
    }
    Ok(Next::More)
}

fn noted(id: i64, order: &Order, (validity, uid): (u32, u32)) -> Result<()> {
    let folder = far_of(id, order.shelf)?;
    let is_same = |row: &FarFolder| !row.gone && row.validity == i64::from(validity);
    let Some(folder) = folder.filter(is_same) else {
        return Ok(());
    };
    let known = FarLetter::query()
        .filter(FarLetter::FOLDER.eq(i64::from(folder.id)))
        .filter(FarLetter::UID.eq(i64::from(uid)));
    let Some(before) = FarLetter::find(order.row.into())? else {
        return Ok(());
    };
    if known.first()?.is_some() {
        return Ok(());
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
    .map(|_| ())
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

fn refused(order: &Order) -> Result<()> {
    let tries = statement(
        "UPDATE wish SET tries = tries + 1, via = $3 WHERE id = $1 AND version = $2 RETURNING tries",
    );
    let tries = tries.bind(order.wish).bind(order.version).bind(order.via);
    let tries = tries.one::<(i32,)>()?;
    let Some((tries,)) = tries else {
        return Ok(());
    };
    let place = usize::try_from(tries - 1).unwrap_or(0);
    statement("UPDATE wish SET due_at = now() + $2 * interval '1 second' WHERE id = $1")
        .bind(order.wish)
        .bind(PAUSES[place.min(PAUSES.len() - 1)])
        .execute()?;
    if tries == super::PATIENT {
        return told(order.wish);
    }
    Ok(())
}

fn told(wish: i64) -> Result<()> {
    let mailbox = Wish::find(wish.into())?.map_or(0, |wish| wish.mailbox);
    acloud::live::changed(crate::hooks::boxes(&connected::owner(mailbox.into())))
}

pub fn carried(id: i64, round: i64, order: &Order, done: &Done) -> Result<()> {
    hold(id, round)?;
    let _turn = Turn::take(&connected::owner(id.into()))?;
    match (done, order.act) {
        (Done::Refused, _) => return refused(order),
        (Done::Renewed, _) => {
            return statement("UPDATE wish SET via = $2 WHERE id = $1")
                .bind(order.wish)
                .bind(order.via)
                .execute()
                .map(|_| ());
        }
        (Done::Missing, _) => drop_rows(&[order.row])?,
        (Done::Moved(new), _) => {
            if let Some(new) = new {
                noted(id, order, *new)?;
            }
            drop_rows(&[order.row])?;
        }
        (Done::Well, Act::Erase) => drop_rows(&[order.row])?,
        (Done::Well, Act::Mark(sign, is)) => marked(order, sign, is)?,
        (Done::Well, Act::Make) => made(id, order)?,
        (Done::Well, Act::Check | Act::Move) => {}
    }
    let via = match (done, order.act) {
        (Done::Missing, _) | (Done::Well, Act::Make) => order.via,
        (Done::Moved(_), _) => order.shelf,
        (Done::Well, Act::Erase) => ERASED,
        _ => 0,
    };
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
