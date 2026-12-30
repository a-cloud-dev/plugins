use acloud::db::statement;
use acloud::prelude::*;

use super::{Act, BACK, FLAGGED, Next, Order, PLACE, SEEN, Sign, Spot};
use crate::connected::{self, hold};
use crate::store::tables::Shelf;
use crate::store::{self, DRAFTS, INBOX, JUNK, TRASH, Turn, numbers};
use crate::tables::{FarFolder, Wish};

pub(super) const PAUSES: [i64; 4] = [300, 900, 3600, 21_600];
const AT_ONCE: usize = 100;
pub(super) const ERASED: i64 = -1;

pub(super) struct Lying {
    row: i64,
    uid: i64,
    pub(super) seen: bool,
    pub(super) flagged: bool,
    far: String,
    validity: i64,
    pub(super) shelf: i64,
    kind: String,
}

pub(super) enum Decision {
    Order(Order),
    Done,
    GiveWay(i64),
    Unsure(i64),
    Back,
    Wait,
}

type Found = (i64, i64, bool, bool, String, i64, i64, String);

pub(super) fn lying(wish: &Wish) -> Result<Vec<Lying>> {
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

pub(super) fn is_original(wish: &Wish, one: &Lying) -> bool {
    one.shelf != wish.via && origins(wish).contains(&one.shelf)
}

fn covers(wish: &Wish, one: &Lying) -> bool {
    one.shelf == wish.via || origins(wish).contains(&one.shelf)
}

pub(super) fn origins(wish: &Wish) -> Vec<i64> {
    let listed = wish.origins.trim_matches(['{', '}']).split(',');
    listed.filter_map(|shelf| shelf.parse().ok()).collect()
}

fn spot(one: &Lying) -> Result<Spot> {
    let number = |value: i64| u32::try_from(value).map_err(|_| Error::invalid("a broken number"));
    Ok(Spot {
        far: one.far.clone(),
        validity: number(one.validity)?,
        uid: number(one.uid)?,
    })
}

fn order(wish: &Wish, one: &Lying, act: Act) -> Result<Order> {
    Ok(Order {
        wish: wish.id.into(),
        version: wish.version,
        act,
        row: one.row,
        at: spot(one)?,
        from: one.shelf,
        twin: None,
        target: String::new(),
        shelf: 0,
        via: wish.via,
    })
}

pub(super) fn far_of(mailbox: i64, shelf: i64) -> Result<Option<FarFolder>> {
    let all = FarFolder::query()
        .filter(FarFolder::MAILBOX.eq(mailbox))
        .filter(FarFolder::SHELF.eq(shelf));
    let all = all.order_by("id").all()?;
    let live = all.iter().rposition(|row| !row.gone);
    Ok(live
        .or(all.len().checked_sub(1))
        .and_then(|place| all.into_iter().nth(place)))
}

pub(super) fn is_looked_at(wish: &Wish, shelf: i64) -> Result<bool> {
    let folder = far_of(wish.mailbox, shelf)?;
    Ok(folder.is_none_or(|row| row.whole || row.gone))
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

fn moving(wish: &Wish, one: &Lying, shelf: i64) -> Result<Decision> {
    let known = far_of(wish.mailbox, shelf)?;
    let is_there = known.as_ref().is_some_and(|row| !row.gone);
    let target = match (known, Shelf::find(shelf.into())?) {
        (Some(row), _) => row.far,
        (None, Some(made)) => new_name(wish.mailbox, &made.name)?,
        (None, None) => return Ok(Decision::GiveWay(one.shelf)),
    };
    let act = if is_there { Act::Move } else { Act::Make };
    Ok(Decision::Order(Order {
        target,
        shelf,
        ..order(wish, one, act)?
    }))
}

fn told(wish: &Wish, one: &Lying, act: Act) -> Result<Decision> {
    order(wish, one, act).map(Decision::Order)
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
        (Some(one), _) => told(wish, one, Act::Mark(sign, is)),
        (None, Some(one)) if wish.via != 0 => told(wish, one, Act::Mark(sign, is)),
        (None, Some(_)) => Ok(Decision::Done),
        (None, None) => Ok(Decision::Wait),
    }
}

fn place(turn: &Turn, wish: &Wish) -> Result<Decision> {
    if wish.value == BACK {
        return Ok(Decision::Back);
    }
    let lying = lying(wish)?;
    let mut ours = lying.iter().filter(|one| covers(wish, one));
    let Some(one) = ours.find(|one| one.shelf != wish.value) else {
        return ended(wish, &lying);
    };
    let is_last = [TRASH, JUNK, DRAFTS].contains(&one.kind.as_str());
    let goal = match wish.value {
        0 if is_last => return told(wish, one, Act::Erase),
        0 => store::of_kind(&turn.person, TRASH)?.id.into(),
        shelf => shelf,
    };
    if let Some(there) = lying.iter().find(|there| there.shelf == goal)
        && one.shelf == wish.via
    {
        return Ok(Decision::Order(Order {
            twin: Some(spot(there)?),
            ..order(wish, one, Act::Erase)?
        }));
    }
    let mut twins = lying.iter();
    let twin = twins.find(|twin| twin.shelf == goal && twin.row > wish.known);
    match twin.filter(|_| wish.via == goal) {
        Some(twin) => Ok(Decision::Order(Order {
            twin: Some(spot(twin)?),
            ..order(wish, one, Act::Erase)?
        })),
        None if wish.via == goal => Ok(Decision::Unsure(goal)),
        None => moving(wish, one, goal),
    }
}

fn ended(wish: &Wish, lying: &[Lying]) -> Result<Decision> {
    match lying.iter().find(|one| one.shelf == wish.value) {
        Some(_) if ![0, wish.value].contains(&wish.via) && !is_looked_at(wish, wish.via)? => {
            Ok(Decision::Unsure(wish.via))
        }
        Some(one) if wish.via != 0 && wish.via != wish.value => told(wish, one, Act::Check),
        Some(_) => Ok(Decision::Done),
        None if wish.via == ERASED => Ok(Decision::Done),
        None => Ok(lying
            .last()
            .map_or(Decision::Wait, |other| Decision::GiveWay(other.shelf))),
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
    statement("UPDATE wish SET open = false, via = 0, tries = 0, origins = $2 WHERE id = $1")
        .bind(i64::from(wish.id))
        .bind(numbers(&[wish.value]))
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

pub(super) fn must_be_looked_at(id: i64, shelf: i64) -> Result<()> {
    statement("UPDATE far_folder SET whole = false WHERE mailbox = $1 AND shelf = $2")
        .bind(id)
        .bind(shelf)
        .execute()
        .map(|_| ())
}

pub fn next(id: i64, round: i64) -> Result<Next> {
    hold(id, round)?;
    if !super::is_due(id)? {
        return Ok(Next::Nothing);
    }
    let turn = Turn::take(&connected::owner(id.into()))?;
    for _ in 0..AT_ONCE {
        let Some(wish) = due(id)? else {
            return Ok(Next::Nothing);
        };
        match decide(&turn, &wish)? {
            Decision::Done => finish(&wish)?,
            Decision::GiveWay(_) | Decision::Unsure(_) | Decision::Back | Decision::Wait => {}
            Decision::Order(order) => {
                statement("UPDATE wish SET via = $2 WHERE id = $1")
                    .bind(order.wish)
                    .bind(order.begun())
                    .execute()?;
                if order.act == Act::Move {
                    must_be_looked_at(id, order.shelf)?;
                }
                return Ok(Next::Order(order));
            }
        }
    }
    Ok(Next::More)
}
