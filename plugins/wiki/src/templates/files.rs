use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::access::Access;
use crate::attachments;
use crate::document;
use crate::language::refuse;
use crate::tables::Attachment;

const MOST: usize = 100;

#[derive(Table)]
pub struct TemplateFile {
    pub id: Id,
    #[references(Template, on_delete = cascade)]
    #[index]
    pub template: Id,
    #[person(stays)]
    pub owner: String,
    pub name: String,
    pub media_type: String,
    pub size: i64,
    #[index]
    pub blob: String,
    pub created_at: Timestamp,
}

impl TemplateFile {
    fn lent(self) -> Attachment {
        Attachment {
            newest: None,
            deleted_at: None,
            id: self.id,
            page: self.template,
            owner: self.owner,
            name: self.name,
            media_type: self.media_type,
            size: self.size,
            blob: self.blob,
            created_at: self.created_at,
        }
    }
}

pub fn of(template: Id) -> Result<Vec<Attachment>> {
    let rows = TemplateFile::query()
        .filter(TemplateFile::TEMPLATE.eq(template))
        .order_by(TemplateFile::ID)
        .all()?;
    Ok(rows.into_iter().map(TemplateFile::lent).collect())
}

fn add(template: Id, one: &Attachment) -> Result<()> {
    TemplateFile::insert(NewTemplateFile {
        template,
        owner: one.owner.clone(),
        name: one.name.clone(),
        media_type: one.media_type.clone(),
        size: one.size,
        blob: one.blob.clone(),
        created_at: one.created_at,
    })?;
    Ok(())
}

pub fn borrow(template: Id, doc: &Value, held: &[Attachment]) -> Result<()> {
    let wanted = document::extract(doc).uploads;
    held.iter()
        .filter(|one| wanted.contains(&one.blob))
        .take(MOST)
        .try_for_each(|one| add(template, one))
}

fn upload(template: Id, person: &str, file: &Blob) -> Result<()> {
    if !attachments::is_real_picture(file)? {
        return Err(refuse(
            "Only pictures fit into a template",
            "In eine Vorlage passen nur Bilder",
        ));
    }
    attachments::fits(file)?;
    file.keep()?;
    TemplateFile::insert(NewTemplateFile {
        template,
        owner: person.to_owned(),
        name: attachments::clean_name(&file.name),
        media_type: file.media_type.clone(),
        size: i64::try_from(file.size)?,
        blob: file.id.clone(),
        created_at: Timestamp::now(),
    })?;
    Ok(())
}

pub fn settle(access: &Access, template: Id, (doc, files): (&Value, &[Blob])) -> Result<()> {
    let wanted = document::extract(doc).uploads;
    let held = of(template)?;
    for blob in wanted.iter().take(MOST) {
        if held.iter().any(|one| one.blob == *blob) {
            continue;
        }
        if let Some(file) = files.iter().find(|file| file.id == *blob) {
            upload(template, access.me(), file)?;
        } else if let Some(found) = attachments::elsewhere(access, blob)? {
            add(template, &found)?;
        }
    }
    let mut left = Vec::new();
    for one in held {
        if !wanted.contains(&one.blob) {
            TemplateFile::delete(one.id)?;
            left.push(one.blob);
        }
    }
    attachments::release_if_unused(left)
}

pub fn give(template: Id, page: Id) -> Result<()> {
    let there = attachments::of(page)?;
    of(template)?
        .iter()
        .filter(|one| there.iter().all(|held| held.blob != one.blob))
        .try_for_each(|one| attachments::copy_one(one, page).map(drop))
}

pub fn of_space(space: Id) -> Result<Vec<String>> {
    let rows: Vec<(String,)> = statement(
        "SELECT DISTINCT f.blob FROM template_file f JOIN template t ON t.id = f.template WHERE t.space = $1 LIMIT 5000",
    )
    .bind(space)
    .rows()?;
    Ok(rows.into_iter().map(|(blob,)| blob).collect())
}

pub fn drawn(template: Id, doc: Value) -> Result<Value> {
    crate::embed::drawn(&of(template)?, doc, &mut crate::embed::Budget::default())
}

pub fn in_use(blobs: &[String]) -> Result<Vec<String>> {
    let rows: Vec<(String,)> = statement(
        "SELECT DISTINCT blob FROM template_file WHERE blob = ANY(ARRAY(SELECT jsonb_array_elements_text($1)))",
    )
    .bind(Json(json!(blobs)))
    .rows()?;
    Ok(rows.into_iter().map(|(blob,)| blob).collect())
}
