use acloud::files::{self, EntryKind};
use acloud::prelude::*;
use acloud::{ErrorKind, Id};

use super::{history, load};
use crate::access::{self, Level};
use crate::tables::{Attachment, NewAttachment};
use crate::{dates, fail, signals};

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct AttachmentView {
    pub id: i64,
    pub file_id: String,
    pub name: Option<String>,
    pub size: Option<u64>,
    pub accessible: bool,
    pub added_by: Option<String>,
    pub created_at: i64,
}

pub fn visible_file(id: &str) -> Result<Option<files::Entry>> {
    match files::get(id) {
        Ok(entry) => Ok(Some(entry)),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied) => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn attach(issue: i64, file: &str) -> Result<()> {
    let loaded = load(issue, Level::Member)?;
    let entry = visible_file(file)?
        .ok_or_else(|| fail::invalid("Unknown file.", "Unbekannte Datei."))?;
    if entry.kind == EntryKind::Folder {
        return Err(fail::invalid(
            "Attach a file, not a folder.",
            "Bitte eine Datei anhängen, keinen Ordner.",
        ));
    }
    let existing = Attachment::query()
        .filter(Attachment::ISSUE_ID.eq(issue))
        .filter(Attachment::FILE_ID.eq(file.to_owned()))
        .count()?;
    if existing == 0 {
        Attachment::insert(NewAttachment {
            issue_id: issue,
            file_id: file.to_owned(),
            added_by: access::person(),
            created_at: dates::now(),
        })?;
        history::activity(issue, "attachment", None, Some(entry.name))?;
        signals::issue_changed(&loaded.issue, &loaded.project.key)?;
    }
    Ok(())
}

pub fn detach(id: i64) -> Result<i64> {
    let attachment = Attachment::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    let loaded = load(attachment.issue_id, Level::Member)?;
    Attachment::delete(attachment.id)?;
    signals::issue_changed(&loaded.issue, &loaded.project.key)?;
    Ok(loaded.issue.id.get())
}
