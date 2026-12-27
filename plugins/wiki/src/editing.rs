use acloud::pages::{Answer, show};
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::Access;
use crate::attachments;
use crate::content::{self, DraftView, OtherDraft};
use crate::document;
use crate::drafts;
use crate::fills::{self, Fill, Offer};
use crate::frame::Frame;
use crate::live;
use crate::names::{Names, PersonRef};
use crate::status::{self, Status};
use crate::tables::WikiPage;
use crate::together;
use crate::views::{ShownPicture, pictures, with_files};
use crate::wanted::when;

#[acloud::view]
pub struct EditPage {
    pub frame: Frame,
    pub id: Id,
    pub me: String,
    pub room: Option<Id>,
    pub draft: DraftView,
    pub with: Vec<PersonRef>,
    pub old: Option<OldDraft>,
    pub published: bool,
    pub status: Option<Status>,
    pub images: Vec<ShownPicture>,
    pub others: Vec<OtherDraft>,
    pub blocks: Vec<Fill>,
    pub offers: Vec<Offer>,
}

#[data]
pub struct OldDraft {
    pub title: String,
    pub doc: Value,
    pub updated_at: Timestamp,
}

fn old(page: &WikiPage, me: &str) -> Result<Option<OldDraft>> {
    if page.published.is_none() {
        return Ok(None);
    }
    Ok(drafts::own(page.id, me)?.map(|draft| OldDraft {
        title: draft.title,
        doc: draft.doc.0,
        updated_at: draft.updated_at,
    }))
}

pub fn show_page(access: &Access, id: Id) -> Result<Answer> {
    let page = access.editable(id)?.page;
    let room = together::enter(access, &page)?;
    let me = access.me();
    let (holder, others, old) = match room {
        Some(_) => (drafts::keeper(&page), Vec::new(), old(&page, me)?),
        None => (me, drafts::others(id, me)?, None),
    };
    let held = attachments::of(id)?;
    let with = drafts::writers(id, holder, me)?;
    let names = Names::of(others.iter().map(|(person, _)| person).chain(&with))?;
    let draft = content::edit_state(holder, &page)?;
    let used = document::extract(&draft.doc).blocks;
    let answer = show(&EditPage {
        blocks: fills::of(access, &page, &used)?,
        offers: when("offers", || fills::offers(access, &page))?,
        frame: Frame::on_page(access, &page)?,
        me: me.to_owned(),
        id,
        room: room.map(|room| room.id),
        draft,
        with: with.iter().map(|person| names.person(person)).collect(),
        old,
        published: page.published.is_some(),
        status: status::of(id)?,
        images: pictures(&held),
        others: others
            .into_iter()
            .map(|(person, updated_at)| OtherDraft {
                person: names.name(&person),
                updated_at,
            })
            .collect(),
    })?;
    Ok(live::with_draft(with_files(answer, &held, false)?, id))
}
