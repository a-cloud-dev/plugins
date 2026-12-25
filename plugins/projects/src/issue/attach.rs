use std::io::BufRead;

use acloud::blobs::{self, Blob};
use acloud::files;
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;

use super::{history, load, pack};
use crate::access::{self, Level};
use crate::names::Names;
use crate::tables::{Attachment, NewAttachment};
use crate::{dates, fail, signals};

const AT_MOST: i64 = 50;
const MOST_COPIED: u64 = 100 * 1024 * 1024;
const PREVIEWED: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct AttachmentView {
    pub id: i64,
    pub name: String,
    pub media_type: String,
    pub size: u64,
    pub preview: bool,
    pub added_by: Option<String>,
    pub created_at: i64,
}

fn of(issue: i64) -> Result<Vec<Attachment>> {
    crate::once::of(format!("attachments:{issue}"), || {
        Attachment::query()
            .filter(Attachment::ISSUE_ID.eq(issue))
            .order_by("id")
            .all()
    })
}

fn has_preview(file: &Blob) -> bool {
    PREVIEWED.contains(&file.media_type.as_str())
}

pub fn views(issue: i64) -> Result<Vec<AttachmentView>> {
    let found = of(issue)?;
    let names = Names::load(found.iter().map(|a| a.added_by.clone()))?;
    Ok(found
        .into_iter()
        .map(|a| AttachmentView {
            id: a.id.get(),
            preview: has_preview(&a.file.0),
            added_by: names.get(&a.added_by),
            name: a.file.0.name,
            media_type: a.file.0.media_type,
            size: a.file.0.size,
            created_at: a.created_at,
        })
        .collect())
}

pub fn with_files(mut answer: Answer, issue: i64) -> Result<Answer> {
    for attachment in of(issue)? {
        let file = &attachment.file.0;
        let id = attachment.id;
        answer = answer.file(&format!("file-{id}"), file, Presentation::Download);
        if has_preview(file) {
            answer = answer.file(&format!("picture-{id}"), file, Presentation::Inline);
        }
    }
    Ok(answer)
}

pub fn packed(answer: Answer, issue: i64, key: &str) -> Result<Answer> {
    let files: Vec<Blob> = of(issue)?.into_iter().map(|one| one.file.0).collect();
    if files.is_empty() || !pack::fits(&files) {
        return Err(fail::invalid(
            "Only files of up to 100 MB together fit into one download.",
            "Nur Dateien bis zusammen 100 MB passen in einen Download.",
        ));
    }
    let made = pack::of(&format!("{key}.zip"), &files)?;
    crate::transfer::export::kept_for_now(&made)?;
    Ok(answer.file("all-files", &made, Presentation::Download))
}

pub fn attach(issue: i64, files: Vec<Blob>) -> Result<()> {
    let loaded = load(issue, Level::Member)?;
    if files.is_empty() {
        return Err(fail::invalid("Choose a file.", "Bitte eine Datei wählen."));
    }
    let held = Attachment::query()
        .filter(Attachment::ISSUE_ID.eq(issue))
        .count()?;
    if held + files.len() as i64 > AT_MOST {
        return Err(fail::invalid(
            "An issue holds at most 50 files.",
            "Ein Vorgang hat höchstens 50 Dateien.",
        ));
    }
    stored(issue, files)?;
    signals::issue_changed(&loaded.issue, &loaded.project.key)?;
    crate::rules::queue(&loaded.issue, "attached")
}

pub fn stored(issue: i64, files: Vec<Blob>) -> Result<()> {
    for file in files {
        file.keep()?;
        history::activity(issue, "attachment", None, Some(file.name.clone()))?;
        Attachment::insert(NewAttachment {
            issue_id: issue,
            file: Json(file),
            added_by: access::person(),
            created_at: dates::now(),
        })?;
    }
    Ok(())
}

pub fn attach_from_drive(issue: i64, node: &str) -> Result<()> {
    load(issue, Level::Member)?;
    let chosen = files::get(node)?;
    if chosen.is_folder() || chosen.size > MOST_COPIED {
        return Err(fail::invalid(
            "Choose a file of at most 100 MB.",
            "Bitte eine Datei mit höchstens 100 MB wählen.",
        ));
    }
    attach(issue, vec![doubled(&chosen.open()?)?])
}

fn doubled(file: &Blob) -> Result<Blob> {
    let mut upload = blobs::create(&file.name, &file.media_type)?;
    let mut reader = file.reader();
    loop {
        let read = reader
            .fill_buf()
            .map_err(|error| Error::internal(error.to_string()))?;
        if read.is_empty() {
            break;
        }
        let length = read.len();
        upload.write(read)?;
        reader.consume(length);
    }
    let made = upload.finish()?;
    made.keep()?;
    Ok(made)
}

pub fn copy(from: i64, to: i64) -> Result<()> {
    let held = of(from)?;
    if held.iter().map(|a| a.file.0.size).sum::<u64>() > MOST_COPIED {
        return Err(fail::invalid(
            "The files are larger than 100 MB together. Clone without them.",
            "Die Dateien sind zusammen größer als 100 MB. Bitte ohne sie klonen.",
        ));
    }
    for attachment in held {
        Attachment::insert(NewAttachment {
            issue_id: to,
            file: Json(doubled(&attachment.file.0)?),
            added_by: attachment.added_by,
            created_at: attachment.created_at,
        })?;
    }
    Ok(())
}

fn readable(id: i64, need: Level) -> Result<(Attachment, super::Loaded)> {
    let attachment = Attachment::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    let loaded = load(attachment.issue_id, need)?;
    Ok((attachment, loaded))
}

pub fn content(id: i64) -> Result<Blob> {
    Ok(readable(id, Level::Viewer)?.0.file.0)
}

pub fn detach(id: i64) -> Result<i64> {
    let (attachment, loaded) = readable(id, Level::Member)?;
    let file = attachment.file.0;
    file.release()?;
    Attachment::delete(attachment.id)?;
    history::activity(loaded.issue.id.get(), "attachment", Some(file.name), None)?;
    signals::issue_changed(&loaded.issue, &loaded.project.key)?;
    Ok(loaded.issue.id.get())
}

pub fn release_of_issue(issue: i64) -> Result<()> {
    of(issue)?.iter().try_for_each(|a| a.file.0.release())
}

pub fn release_of_project(project: i64) -> Result<()> {
    let found: Vec<(Json<Blob>,)> = acloud::db::statement(
        r#"SELECT a."file" FROM "attachment" a JOIN "issue" i ON i."id" = a."issue_id"
           WHERE i."project_id" = $1"#,
    )
    .bind(project)
    .rows()?;
    found.iter().try_for_each(|(file,)| file.0.release())
}
