use std::collections::BTreeSet;

use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::Access;
use crate::blocks::renewed;
use crate::drafts;
use crate::inputs::{DraftInput, PublishInput};
use crate::language::refuse;
use crate::pages::{blank_if_missing, clean_title};
use crate::tables::WikiPage;
use crate::versions::Authors;
use crate::{attachments, document, notify, removal, rooms, titles, together, versions};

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

pub fn published_doc(page: &WikiPage) -> Result<Option<Value>> {
    let Some(number) = page.published else {
        return Ok(None);
    };
    Ok(Some(versions::find(page.id, number)?.doc.0))
}

pub fn shown_doc(access: &Access, page: &WikiPage) -> Result<Value> {
    if page.published.is_some() {
        let doc = renewed(blank_if_missing(published_doc(page)?));
        return titles::current(access, page.id, doc);
    }
    let draft = drafts::own(page.id, access.me())?;
    Ok(renewed(blank_if_missing(draft.map(|draft| draft.doc.0))))
}

pub struct DraftText {
    pub title: String,
    pub doc: Value,
}

pub fn shared_state(page: &WikiPage) -> Result<DraftText> {
    Ok(match drafts::own(page.id, drafts::keeper(page))? {
        Some(draft) => DraftText {
            title: draft.title,
            doc: draft.doc.0,
        },
        None => DraftText {
            title: page.title.clone(),
            doc: blank_if_missing(published_doc(page)?),
        },
    })
}

pub fn edit_state(holder: &str, page: &WikiPage) -> Result<DraftView> {
    let version = page.published.unwrap_or(0);
    if let Some(draft) = drafts::own(page.id, holder)? {
        return Ok(DraftView {
            title: draft.title,
            doc: renewed(draft.doc.0),
            base: draft.base_number,
            version,
            saved_at: Some(draft.updated_at),
            publish_at: draft.publish_at,
        });
    }
    Ok(DraftView {
        title: page.title.clone(),
        doc: renewed(blank_if_missing(published_doc(page)?)),
        base: version,
        version,
        saved_at: None,
        publish_at: None,
    })
}

fn require_newest(access: &Access, page: &WikiPage, input: &DraftInput) -> Result<()> {
    if page.published.is_none() && rooms::of(page.id)?.is_some() {
        return Err(refuse(
            "This page is open in a newer window. Open it again",
            "Diese Seite ist in einem neueren Fenster offen. Öffne sie noch einmal",
        ));
    }
    let held = drafts::own(page.id, access.me())?;
    let is_newest = held.is_none_or(|draft| {
        Some(draft.updated_at) == input.since
            || (draft.title == input.title.trim() && draft.doc.0 == input.doc)
    });
    if input.force || is_newest {
        return Ok(());
    }
    Err(Error::conflict(crate::language::pick(
        access.german(),
        "Dieser Entwurf wurde in einem anderen Fenster geändert",
        "This draft was changed in another window",
    )))
}

pub fn save_draft(access: &Access, id: Id, input: DraftInput, files: &[Blob]) -> Result<Timestamp> {
    let page = access.editable(id)?.page;
    document::check(&input.doc)?;
    let title = clean_title(&input.title)?;
    require_newest(access, &page, &input)?;
    let doc = input.doc;
    attachments::adopt(access, id, &doc, files)?;
    let current = page.published.unwrap_or(0);
    let base = input.base.unwrap_or(current).clamp(0, current);
    drafts::put(id, access.me(), title, doc, base)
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
    drafts::discard(id, access.me())?;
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

pub fn publish(access: &Access, id: Id, mut input: PublishInput) -> Result<i32> {
    input.summary = versions::own_words(&input.summary);
    let number = bring_out(access, id, input, &[])?;
    together::start_again(id)?;
    drafts::clear(id, access.me())?;
    Ok(number)
}

pub fn bring_out(access: &Access, id: Id, input: PublishInput, with: &[String]) -> Result<i32> {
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
    let by = Authors {
        first: access.me(),
        with,
    };
    let (number, _) = versions::write(&page, by, &title, &input.doc, &summary)?;
    crate::index::refresh(&[id])?;
    let fresh = mentioned(&input.doc)
        .difference(&before.unwrap_or_default())
        .cloned()
        .collect();
    notify::published(access, &page, &title, (number, with), &fresh, input.quiet)?;
    crate::live::text_changed(id)?;
    crate::live::tree_changed(page.space)?;
    Ok(number)
}
