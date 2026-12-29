use acloud::prelude::*;

use super::{Sorter, WAITING};
use crate::mailbox::{self, Folders, Marks, Narrow};
use crate::people::Me;

const TALKS_A_STEP: u32 = 10;

pub fn settle(owner: &str) -> Result<bool> {
    mailbox::on_behalf_of(owner, step)
}

fn step() -> Result<bool> {
    let narrow = Narrow {
        label: WAITING.to_owned(),
        ..Narrow::default()
    };
    let talks = mailbox::talks(&narrow, None, TALKS_A_STEP)?.talks;
    if talks.is_empty() {
        return Ok(false);
    }
    let (me, folders) = (Me::load()?, Folders::load()?);
    let sorter = Sorter::load(&me, &folders)?;
    let heads = mailbox::heads(&talks)?;
    let waiting = heads
        .iter()
        .filter(|head| head.labels.iter().any(|one| one == WAITING));
    let waiting: Vec<String> = waiting.map(|head| head.id.clone()).collect();
    let marks = Marks {
        remove: vec![WAITING.to_owned()],
        ..Marks::default()
    };
    mailbox::mark(&waiting, &marks)?;
    for some in waiting.chunks(mailbox::LETTERS_AT_ONCE) {
        sorter.sort(&heads, &mailbox::letters(some)?)?;
    }
    Ok(true)
}
