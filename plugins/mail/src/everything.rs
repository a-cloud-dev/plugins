use acloud::prelude::*;

use crate::deeds::{Deed, Doer};
use crate::inputs::{AllDone, AllInput};
use crate::listing::{self, Sight};
use crate::mailbox::{self, Folders};
use crate::people::Me;
use crate::places::Place;
use crate::prefs::{self, Prefs};
use crate::search;
use crate::wishes;

const A_STEP: u32 = 100;
const ACTS: [&str; 11] = [
    "read", "unread", "star", "unstar", "label", "archive", "trash", "spam", "move", "delete",
    "inbox",
];

pub fn run(me: &Me, folders: &Folders, input: AllInput) -> Result<AllDone> {
    let mut sight = Sight::load(me, folders)?;
    sight.prefs = Some(Prefs::from(&prefs::load(&me.id)?));
    let after = input.after.as_deref();
    let (talks, next) = if input.q.trim().is_empty() {
        let place = Place::read(&input.place);
        let mut narrow = place.narrow(folders)?;
        narrow.unread = input.unread;
        let page = mailbox::talks(&narrow, after, A_STEP)?;
        let talks = match place {
            Place::Inbox => listing::primary(&sight, page.talks)?,
            _ => page.talks,
        };
        (talks, page.next)
    } else {
        let found = search::for_all(&sight, &input.q, after)?;
        (
            found.rows.into_iter().map(|row| row.id).collect(),
            found.next,
        )
    };
    if talks.is_empty() {
        return Ok(AllDone {
            changed: 0,
            next,
            rest: false,
        });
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
    let undo = Doer::new(me, folders, &deed)?.run(&deed)?;
    wishes::follow(&me.id, &undo)?;
    Ok(AllDone {
        changed,
        next,
        rest: !undo.rest.is_empty(),
    })
}
