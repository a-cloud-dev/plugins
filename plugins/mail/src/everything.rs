use acloud::prelude::*;

use crate::deeds::{Deed, Doer};
use crate::inputs::{AllDone, AllInput};
use crate::listing::Sight;
use crate::mailbox::{self, Folders};
use crate::people::Me;
use crate::places::Place;
use crate::search;

const A_STEP: u32 = 100;
const ACTS: [&str; 12] = [
    "read", "unread", "star", "unstar", "label", "unlabel", "archive", "trash", "spam", "move",
    "delete", "inbox",
];

pub fn run(me: &Me, folders: &Folders, input: AllInput) -> Result<AllDone> {
    let sight = Sight::load(me, folders)?;
    let after = input.after.as_deref();
    let (talks, next) = if input.q.trim().is_empty() {
        let mut narrow = Place::read(&input.place).narrow(folders)?;
        narrow.unread = input.unread;
        let page = mailbox::talks(&narrow, after, A_STEP)?;
        let talks = page.talks;
        (talks, page.next)
    } else {
        let found = search::run(&sight, &me.id, &input.q, after)?;
        (
            found.rows.into_iter().map(|row| row.id).collect(),
            found.next,
        )
    };
    if talks.is_empty() {
        return Ok(AllDone { changed: 0, next });
    }
    if !ACTS.contains(&input.act.as_str()) {
        return Err(Error::invalid("unknown action"));
    }
    let changed = u32::try_from(talks.len()).unwrap_or(u32::MAX);
    let deed = Deed {
        act: input.act,
        talks,
        messages: Vec::new(),
        place: input.place,
        value: input.value,
    };
    Doer::new(me, folders, &deed)?.run(&deed)?;
    Ok(AllDone { changed, next })
}
