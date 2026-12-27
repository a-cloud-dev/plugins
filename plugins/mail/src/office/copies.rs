use acloud::prelude::*;

use crate::store::{self, Added, Arrived, Placed, Turn};

const LONGEST_ID: usize = 500;

fn key(how: &str, arrived: &Arrived) -> Option<String> {
    let id = arrived.shape.envelope.as_deref()?.id.as_deref()?;
    (id.len() <= LONGEST_ID).then(|| format!("{how}:{id}"))
}

pub(super) fn keep(turn: &Turn, arrived: &Arrived) -> Result<()> {
    let own = key("own", arrived);
    if let Some(own) = &own
        && store::delivered(&turn.person, own)?.is_some()
    {
        return Ok(());
    }
    let placed = Placed {
        folder: store::of_kind(&turn.person, store::SENT)?.id.into(),
        delivery: key("handed", arrived),
        seen: true,
        ..Placed::default()
    };
    store::add(turn, arrived, &placed).map(|_| ())
}

pub(super) fn upload(turn: &Turn, arrived: &Arrived, mut placed: Placed) -> Result<Added> {
    let person = turn.person.as_str();
    let kind = store::find(person, placed.folder)?.kind;
    placed.draft |= kind == store::DRAFTS;
    if kind == store::SENT
        && let Some(own) = key("own", arrived)
    {
        let handed = key("handed", arrived).unwrap_or_default();
        if let Some(earlier) = store::delivered(person, &handed)? {
            store::remove(turn, &[earlier])?;
        }
        let is_first = store::delivered(person, &own)?.is_none();
        placed.delivery = is_first.then_some(own);
    }
    store::add(turn, arrived, &placed)?.ok_or_else(Error::not_found)
}

pub fn transfer(turn: &Turn, from: (i64, &[i64]), to: i64, keep: bool) -> Result<Vec<(i64, i64)>> {
    let pairs = store::transfer(turn, from, to, keep)?;
    if store::find(&turn.person, to)?.kind == store::SENT {
        let new: Vec<i64> = pairs.iter().map(|(_, uid)| *uid).collect();
        store::remove(turn, &store::handed(&turn.person, to, &new)?)?;
    }
    Ok(pairs)
}
