use acloud::prelude::*;

use crate::index;
use crate::mailbox::{self, Folders, Kind};
use crate::wishes;

pub(super) const IN_ONE_GO: usize = 400;

pub(super) fn expel(person: &str, folder: &str, messages: &[String]) -> Result<()> {
    let expelled = mailbox::expel(messages, folder)?;
    let shelf = folder.parse().map_err(|_| Error::not_found())?;
    wishes::deleted(person, &expelled.taken, shelf)?;
    index::forget(&expelled.gone)
}

pub fn empty(person: &str, folders: &Folders, kind: Kind) -> Result<bool> {
    let folder = folders.of(kind)?;
    let messages = mailbox::inside(folder, i64::try_from(IN_ONE_GO)?)?;
    expel(person, folder, &messages)?;
    Ok(messages.len() < IN_ONE_GO)
}
