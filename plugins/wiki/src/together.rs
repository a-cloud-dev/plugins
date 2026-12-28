use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::pages::{Answer, invalid, redirect};
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::{Access, Role};
use crate::content;
use crate::drafts::{self, SHARED};
use crate::inputs::{PublishInput, RoomInput, TogetherInput};
use crate::language::refuse;
use crate::pages::clean_title;
use crate::rooms::{self, Room};
use crate::tables::WikiPage;
use crate::{attachments, document, live, ticks, versions};

#[data]
pub struct Reached {
    pub version: u64,
    pub saved: i64,
}

fn room_of(page: Id, room: Id) -> Result<Room> {
    let found = rooms::of(page)?.filter(|held| held.id == room);
    found.ok_or_else(|| {
        refuse(
            "The text was changed elsewhere. Open the page again",
            "Der Text wurde an anderer Stelle geändert. Öffne die Seite noch einmal",
        )
    })
}

pub fn enter(access: &Access, page: &WikiPage) -> Result<Option<Room>> {
    let Some((room, is_new)) = rooms::open(page)? else {
        return Ok(None);
    };
    if is_new && page.published.is_some() {
        drafts::hand_over(page, access.me())?;
    }
    rooms::enter(room.id, access.me())?;
    Ok(Some(room))
}

pub fn stay(access: &Access, page: Id, room: Id) -> Result<()> {
    access.editable(page)?;
    rooms::enter(room_of(page, room)?.id, access.me())
}

pub fn leave(access: &Access, page: Id, room: Id) -> Result<()> {
    access.page(page, Role::View)?;
    let Some(room) = rooms::of(page)?.filter(|held| held.id == room) else {
        return Ok(());
    };
    rooms::leave(room.id, access.me())?;
    let Ok(found) = access.editable(page) else {
        return Ok(());
    };
    if drafts::own(page, drafts::keeper(&found.page))?.is_some() {
        return Ok(());
    }
    if is_behind(&room)? {
        return announce(access, &found.page);
    }
    if rooms::present(room.id)?.is_empty() {
        rooms::close(page)?;
    }
    Ok(())
}

fn announce(access: &Access, page: &WikiPage) -> Result<()> {
    let text = content::shared_state(page)?;
    let base = page.published.unwrap_or(0);
    drafts::put(page.id, drafts::keeper(page), text.title, text.doc, base)?;
    drafts::add_writers(page, vec![access.me().to_owned()])?;
    live::draft_changed(page.id)
}

fn is_behind(room: &Room) -> Result<bool> {
    let held = Room::item(room.id).live().read()?;
    Ok(i64::try_from(held.version)? > room.saved && held.snapshot.is_some())
}

pub fn reached(access: &Access, page: Id, room: Id) -> Result<Reached> {
    access.editable(page)?;
    let room = room_of(page, room)?;
    let held = Room::item(room.id).live().read()?;
    Ok(Reached {
        version: held.snapshot_version,
        saved: room.saved,
    })
}

fn newest(access: &Access, room: &Room, doc: Option<Value>) -> Result<Option<(Value, i64)>> {
    let Some(doc) = doc else {
        return Ok(None);
    };
    let held = Room::item(room.id).live().read()?;
    let saved = i64::try_from(held.snapshot_version)?;
    let is_mine = held.snapshot_by.as_deref() == Some(access.me());
    if !is_mine || saved <= room.saved {
        return Ok(None);
    }
    document::check(&doc)?;
    Ok(Some((doc, saved)))
}

fn hold(access: &Access, page: Id) -> Result<WikiPage> {
    statement("SELECT id FROM wiki_page WHERE id = $1 FOR UPDATE")
        .bind(page)
        .one::<(Id,)>()?;
    Ok(access.editable(page)?.page)
}

pub fn save(access: &Access, id: Id, input: TogetherInput, files: &[Blob]) -> Result<Timestamp> {
    let page = hold(access, id)?;
    let room = room_of(id, input.room)?;
    attachments::take(access, id, files)?;
    let title = input.title.as_deref().map(clean_title).transpose()?;
    let doc = newest(access, &room, input.doc)?;
    let now = Timestamp::now();
    if title.is_none() && doc.is_none() {
        if !files.is_empty() {
            live::draft_changed(id)?;
        }
        return Ok(now);
    }
    let before = content::shared_state(&page)?;
    let (doc, saved) = doc.unwrap_or((before.doc.clone(), room.saved));
    let title = title.unwrap_or_else(|| before.title.clone());
    let is_untouched = page.published.is_some()
        && drafts::own(id, drafts::keeper(&page))?.is_none()
        && title == before.title
        && document::says_the_same(&doc, &before.doc);
    if is_untouched {
        rooms::note_saved(room.id, saved)?;
        return Ok(now);
    }
    let base = page.published.unwrap_or(0);
    drafts::put(id, drafts::keeper(&page), title, doc, base)?;
    let mut writers = rooms::present(room.id)?;
    writers.push(access.me().to_owned());
    drafts::add_writers(&page, writers)?;
    rooms::note_saved(room.id, saved)?;
    live::draft_changed(id)?;
    Ok(now)
}

pub fn publish(access: &Access, id: Id, input: &RoomInput) -> Result<Answer> {
    let page = hold(access, id)?;
    let room = room_of(id, input.room)?;
    if input.reach.is_some_and(|reach| room.saved < reach) {
        return Ok(invalid("waiting", "-"));
    }
    bring_out(access, &page, input)?;
    Ok(redirect(format!("/pages/{id}")))
}

pub fn bring_out(access: &Access, page: &WikiPage, note: &RoomInput) -> Result<()> {
    let mut text = content::shared_state(page)?;
    let room = rooms::of(page.id)?;
    let has_ticks = match &room {
        Some(room) => ticks::carry(page.id, room.opened_at, &mut text.doc)?,
        None => false,
    };
    let keeper = drafts::keeper(page);
    let with = drafts::writers(page.id, keeper, access.me())?;
    let input = PublishInput {
        title: note.title.clone().unwrap_or(text.title),
        doc: text.doc,
        expected: None,
        summary: versions::own_words(&note.summary),
        quiet: note.quiet,
    };
    content::bring_out(access, page.id, input, &with)?;
    drafts::clear(page.id, keeper)?;
    let Some(room) = room else {
        return Ok(());
    };
    rooms::leave(room.id, access.me())?;
    if has_ticks || rooms::present(room.id)?.is_empty() {
        return rooms::close(page.id);
    }
    rooms::align(&[page.id])?;
    live::draft_changed(page.id)
}

pub fn discard(access: &Access, id: Id) -> Result<Answer> {
    if access.editable(id)?.page.published.is_none() {
        content::discard_draft(access, id)?;
        return Ok(redirect("/"));
    }
    start_again(id)?;
    Ok(redirect(format!("/pages/{id}")))
}

pub fn start_again(page: Id) -> Result<()> {
    drafts::discard(page, SHARED)?;
    rooms::close(page)
}

pub fn is_blank(access: &Access, page: &WikiPage) -> Result<bool> {
    let text = content::shared_state(page)?;
    let is_behind = match rooms::of(page.id)? {
        Some(room) => is_behind(&room)?,
        None => false,
    };
    let is_empty = |node: &Value| {
        node.get("type").is_some_and(|kind| kind == "paragraph")
            && document::children(node).is_empty()
    };
    let has_text = !document::children(&text.doc).iter().all(is_empty);
    Ok(!is_behind && !has_text && access.me() == page.owner)
}
