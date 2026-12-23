use std::collections::BTreeSet;

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::access::{Access, Role};
use crate::document;
use crate::jobs::FileWork;
use crate::jobs::work::RELEASE_FILES;
use crate::language::refuse;
use crate::tables::{Attachment, NewAttachment};

pub const MOST_BYTES: u64 = 250 * 1024 * 1024;
const MOST_PER_PAGE: i64 = 200;
const MOST_RELEASED: usize = 500;
pub const COVER_PREFIX: &str = "attachment:";
const PICTURES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

#[data]
pub struct AttachmentRow {
    pub id: Id,
    pub name: String,
    pub media_type: String,
    pub size: i64,
    pub blob: String,
    pub picture: bool,
}

pub fn is_picture(media_type: &str) -> bool {
    PICTURES.contains(&media_type)
}

fn matches_signature(media_type: &str, head: &[u8]) -> bool {
    match media_type {
        "image/png" => head.starts_with(b"\x89PNG\r\n\x1a\n"),
        "image/jpeg" => head.starts_with(&[0xff, 0xd8, 0xff]),
        "image/gif" => head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a"),
        "image/webp" => head.starts_with(b"RIFF") && head.get(8..12) == Some(b"WEBP"),
        _ => true,
    }
}

pub fn clean_name(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let allowed = |c: &char| !c.is_control() && !"\"<>:|?*".contains(*c);
    let clean: String = base.chars().filter(allowed).take(200).collect();
    match clean.trim() {
        "" | "." | ".." => "file".to_owned(),
        name => name.to_owned(),
    }
}

fn true_type(file: &Blob) -> Result<String> {
    if !is_picture(&file.media_type) {
        return Ok(file.media_type.clone());
    }
    let head = file.read(0, 12)?;
    let is_true = matches_signature(&file.media_type, &head);
    Ok(if is_true {
        file.media_type.clone()
    } else {
        "application/octet-stream".to_owned()
    })
}

pub fn is_real_picture(file: &Blob) -> Result<bool> {
    Ok(is_picture(&true_type(file)?))
}

pub fn of(page: Id) -> Result<Vec<Attachment>> {
    Attachment::query()
        .filter(Attachment::PAGE.eq(page))
        .order_by(Attachment::ID)
        .all()
}

pub fn rows(found: &[Attachment]) -> Vec<AttachmentRow> {
    let shown = found.iter().map(|one| AttachmentRow {
        id: one.id,
        name: one.name.clone(),
        media_type: one.media_type.clone(),
        size: one.size,
        blob: one.blob.clone(),
        picture: is_picture(&one.media_type),
    });
    shown.collect()
}

pub fn fits(file: &Blob) -> Result<()> {
    if file.size > MOST_BYTES {
        return Err(refuse(
            "A file can have at most 250 MB",
            "Eine Datei darf höchstens 250 MB haben",
        ));
    }
    Ok(())
}

pub fn keep(page: Id, person: &str, file: &Blob) -> Result<Attachment> {
    fits(file)?;
    let count = Attachment::query()
        .filter(Attachment::PAGE.eq(page))
        .count()?;
    if count >= MOST_PER_PAGE {
        return Err(refuse(
            "This page already has 200 attachments",
            "An dieser Seite hängen schon 200 Dateien",
        ));
    }
    let media_type = true_type(file)?;
    file.keep()?;
    let name = clean_name(&file.name);
    crate::filed::expect(&name, &file.id)?;
    Attachment::insert(NewAttachment {
        page,
        owner: person.to_owned(),
        name,
        media_type,
        size: i64::try_from(file.size)?,
        blob: file.id.clone(),
        created_at: Timestamp::now(),
    })
}

pub fn attach(access: &Access, page: Id, files: &[Blob]) -> Result<()> {
    access.editable(page)?;
    if files.is_empty() {
        return Err(refuse("Choose a file", "Wähle eine Datei"));
    }
    for file in files {
        keep(page, access.me(), file)?;
    }
    crate::live::text_changed(page)
}

pub fn take(access: &Access, page: Id, files: &[Blob]) -> Result<()> {
    if files.is_empty() {
        return Ok(());
    }
    let held = of(page)?;
    for file in files {
        if !held.iter().any(|one| one.blob == file.id) {
            keep(page, access.me(), file)?;
        }
    }
    Ok(())
}

pub fn elsewhere(access: &Access, blob: &str) -> Result<Option<Attachment>> {
    let found = Attachment::query()
        .filter(Attachment::BLOB.eq(blob.to_owned()))
        .all()?;
    let mut seen = found.into_iter();
    Ok(seen.find(|one| access.page(one.page, Role::View).is_ok()))
}

pub fn adopt(access: &Access, page: Id, doc: &Value, files: &[Blob]) -> Result<()> {
    let wanted = document::extract(doc).uploads;
    if wanted.is_empty() {
        return Ok(());
    }
    let held = of(page)?;
    for blob in wanted {
        if held.iter().any(|one| one.blob == blob) {
            continue;
        }
        if let Some(file) = files.iter().find(|file| file.id == blob) {
            keep(page, access.me(), file)?;
            continue;
        }
        if let Some(found) = elsewhere(access, &blob)? {
            copy_one(&found, page)?;
        }
    }
    Ok(())
}

pub fn copy_one(from: &Attachment, page: Id) -> Result<Attachment> {
    Attachment::insert(NewAttachment {
        page,
        owner: from.owner.clone(),
        name: from.name.clone(),
        media_type: from.media_type.clone(),
        size: from.size,
        blob: from.blob.clone(),
        created_at: from.created_at,
    })
}

pub fn copy_all(from: Id, to: Id, cover: &str) -> Result<String> {
    let mut new_cover = cover.to_owned();
    for one in of(from)? {
        let made = copy_one(&one, to)?;
        if cover == format!("{COVER_PREFIX}{}", one.id) {
            new_cover = format!("{COVER_PREFIX}{}", made.id);
        }
    }
    Ok(new_cover)
}

pub fn delete(access: &Access, id: Id) -> Result<Id> {
    let found = Attachment::get(id)?;
    let page = access.editable(found.page)?.page;
    Attachment::delete(id)?;
    release_if_unused(vec![found.blob])?;
    statement("UPDATE wiki_page SET cover = '' WHERE id = $1 AND cover = $2")
        .bind(page.id)
        .bind(format!("{COVER_PREFIX}{id}"))
        .execute()?;
    crate::live::text_changed(page.id)?;
    Ok(page.id)
}

pub fn release_if_unused(mut blobs: Vec<String>) -> Result<()> {
    let used: Vec<(String,)> = statement(
        "SELECT DISTINCT blob FROM attachment WHERE blob IN (SELECT jsonb_array_elements_text($1))",
    )
    .bind(Json(json!(blobs)))
    .rows()?;
    blobs.retain(|blob| used.iter().all(|(found,)| found != blob));
    crate::filed::forget(&blobs)?;
    let lent = crate::templates::files::in_use(&blobs)?;
    blobs.retain(|blob| !lent.contains(blob));
    if blobs.len() <= MOST_RELEASED {
        return blobs.iter().try_for_each(|blob| blobs::release(blob));
    }
    for some in blobs.chunks(MOST_RELEASED) {
        RELEASE_FILES.enqueue(&FileWork {
            files: some.to_vec(),
        })?;
    }
    Ok(())
}

pub fn release_of(pages: &[Id]) -> Result<()> {
    let mut blobs = BTreeSet::new();
    loop {
        let rows: Vec<(String,)> = statement(
            "DELETE FROM attachment WHERE id IN (
                 SELECT a.id FROM attachment a
                 WHERE a.page IN (SELECT value::bigint FROM jsonb_array_elements_text($1)) LIMIT 4000)
             RETURNING blob",
        )
        .bind(Json(json!(pages)))
        .rows()?;
        if rows.is_empty() {
            break;
        }
        blobs.extend(rows.into_iter().map(|(blob,)| blob));
    }
    let blobs: Vec<String> = blobs.into_iter().collect();
    blobs
        .chunks(2000)
        .try_for_each(|some| release_if_unused(some.to_vec()))
}

pub fn is_picture_of(page: Id, cover: &str) -> Result<bool> {
    let id = cover.strip_prefix(COVER_PREFIX);
    let Some(id) = id.and_then(|id| id.parse::<i64>().ok()) else {
        return Ok(false);
    };
    let found = Attachment::find(id.into())?;
    Ok(found.is_some_and(|one| one.page == page && is_picture(&one.media_type)))
}
