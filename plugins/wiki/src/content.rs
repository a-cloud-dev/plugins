use std::collections::BTreeSet;

use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::Access;
use crate::inputs::{DraftInput, PublishInput};
use crate::language::refuse;
use crate::pages::{blank_if_missing, clean_title};
use crate::tables::{Draft, NewDraft, WikiPage};
use crate::{attachments, document, notify, removal, versions};

#[data]
pub struct DraftView {
    pub title: String,
    pub doc: Value,
    pub base: i32,
    pub version: i32,
    pub saved_at: Option<Timestamp>,
    pub publish_at: Option<Timestamp>,
}

#[data]
pub struct OtherDraft {
    pub person: String,
    pub updated_at: Timestamp,
}

fn own_draft(page: Id, person: &str) -> Result<Option<Draft>> {
    Draft::query()
        .filter(Draft::PAGE.eq(page))
        .filter(Draft::PERSON.eq(person))
        .first()
}

pub fn published_doc(page: &WikiPage) -> Result<Option<Value>> {
    let Some(number) = page.published else {
        return Ok(None);
    };
    Ok(Some(versions::find(page.id, number)?.doc.0))
}

pub fn has_draft(page: Id, person: &str) -> Result<bool> {
    Ok(Draft::query()
        .filter(Draft::PAGE.eq(page))
        .filter(Draft::PERSON.eq(person))
        .count()?
        > 0)
}

pub fn shown_doc(access: &Access, page: &WikiPage) -> Result<Value> {
    if page.published.is_some() {
        return Ok(blank_if_missing(published_doc(page)?));
    }
    let draft = own_draft(page.id, access.me())?;
    Ok(blank_if_missing(draft.map(|draft| draft.doc.0)))
}

pub fn edit_state(access: &Access, page: &WikiPage) -> Result<DraftView> {
    let version = page.published.unwrap_or(0);
    if let Some(draft) = own_draft(page.id, access.me())? {
        return Ok(DraftView {
            title: draft.title,
            doc: draft.doc.0,
            base: draft.base_number,
            version,
            saved_at: Some(draft.updated_at),
            publish_at: draft.publish_at,
        });
    }
    Ok(DraftView {
        title: page.title.clone(),
        doc: blank_if_missing(published_doc(page)?),
        base: version,
        version,
        saved_at: None,
        publish_at: None,
    })
}

pub fn other_drafts(page: Id, me: &str) -> Result<Vec<(String, Timestamp)>> {
    statement(
        "SELECT person, updated_at FROM draft WHERE page = $1 AND person <> $2 ORDER BY updated_at DESC LIMIT 10",
    )
    .bind(page)
    .bind(me.to_owned())
    .rows()
}

pub fn save_draft(access: &Access, id: Id, input: DraftInput, files: &[Blob]) -> Result<Timestamp> {
    let page = access.editable(id)?.page;
    document::check(&input.doc)?;
    let title = clean_title(&input.title)?;
    let doc = input.doc;
    attachments::adopt(access, id, &doc, files)?;
    let now = Timestamp::now();
    if let Some(draft) = own_draft(id, access.me())? {
        Draft {
            title,
            doc: Json(doc),
            updated_at: now,
            ..draft
        }
        .update()?;
        return Ok(now);
    }
    let current = page.published.unwrap_or(0);
    Draft::insert(NewDraft {
        page: id,
        person: access.me().to_owned(),
        title,
        doc: Json(doc),
        base_number: input.base.unwrap_or(current).clamp(0, current),
        updated_at: now,
        publish_at: None,
    })?;
    Ok(now)
}

pub fn discard_draft(access: &Access, id: Id) -> Result<Option<Id>> {
    let page = access.editable(id)?.page;
    if page.published.is_none() && page.owner == access.me() {
        let has_children = WikiPage::query()
            .filter(WikiPage::PARENT.eq(Some(id)))
            .count()?
            > 0;
        if has_children {
            return Err(refuse(
                "Move the pages below this one first",
                "Verschiebe zuerst die Seiten unter dieser Seite",
            ));
        }
        removal::erase(&[id])?;
        return Ok(None);
    }
    statement("DELETE FROM draft WHERE page = $1 AND person = $2")
        .bind(id)
        .bind(access.me().to_owned())
        .execute()?;
    Ok(Some(id))
}

fn mentioned(doc: &Value) -> BTreeSet<String> {
    let found = document::extract(doc).mentions;
    found.iter().map(i64::to_string).collect()
}

pub fn ready(title: &str, doc: &Value) -> Result<String> {
    let title = clean_title(title)?;
    if title.is_empty() {
        return Err(refuse(
            "A page needs a title",
            "Eine Seite braucht einen Titel",
        ));
    }
    document::check(doc)?;
    Ok(title)
}

pub fn publish(access: &Access, id: Id, input: PublishInput) -> Result<i32> {
    let number = bring_out(access, id, input)?;
    statement("DELETE FROM draft WHERE page = $1 AND person = $2")
        .bind(id)
        .bind(access.me().to_owned())
        .execute()?;
    Ok(number)
}

pub fn bring_out(access: &Access, id: Id, input: PublishInput) -> Result<i32> {
    access.editable(id)?;
    let title = ready(&input.title, &input.doc)?;
    statement("SELECT id FROM wiki_page WHERE id = $1 FOR UPDATE")
        .bind(id)
        .one::<(Id,)>()?;
    let page = WikiPage::get(id)?;
    let current = page.published.unwrap_or(0);
    if input.expected.is_some_and(|expected| expected != current) {
        return Err(Error::conflict(crate::language::pick(
            access.german(),
            "Jemand hat inzwischen eine neuere Version veröffentlicht",
            "Someone published a newer version in the meantime",
        )));
    }
    let before = published_doc(&page)?.as_ref().map(mentioned);
    let summary: String = input.summary.trim().chars().take(500).collect();
    let (number, _) = versions::write(&page, access.me(), &title, &input.doc, &summary)?;
    crate::index::refresh(&[id])?;
    let fresh = mentioned(&input.doc)
        .difference(&before.unwrap_or_default())
        .cloned()
        .collect();
    notify::published(access, &page, &title, number, &fresh, input.quiet)?;
    crate::live::text_changed(id)?;
    crate::live::tree_changed(page.space)?;
    Ok(number)
}
