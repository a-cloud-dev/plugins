use std::collections::BTreeSet;
use std::time::Duration;

use acloud::db::statement;
use acloud::pages::{Answer, show};
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::frame::Frame;
use crate::jobs::AskedWork;
use crate::letting::missing;
use crate::names::Names;
use crate::restrictions::Party;
use crate::tables::{AccessRequest, NewAccessRequest, Space, WikiPage};
use crate::{home, notify};

const AGAIN: Duration = Duration::from_secs(86_400);
const KEPT: Duration = Duration::from_secs(90 * 86_400);
const MOST_WORDS: usize = 500;
const MOST_SHOWN: usize = 5;

#[acloud::view]
pub struct ClosedPage {
    pub frame: Frame,
    pub id: Id,
}

#[data]
pub struct AskInput {
    #[serde(default)]
    pub words: String,
}

#[data]
pub struct AskRow {
    pub id: Id,
    pub person: String,
    pub words: String,
    pub asked_at: Timestamp,
    pub space: Option<String>,
    pub pages: Vec<String>,
}

pub fn closed(access: &Access, id: Id) -> Result<Answer> {
    show(&ClosedPage {
        frame: Frame::plain(access)?,
        id,
    })
}

fn is_open(page: &WikiPage) -> Result<bool> {
    let space = Space::get(page.space)?;
    Ok(page.state == "current" && page.published.is_some() && space.archived_at.is_none())
}

fn deciders(page: &WikiPage) -> Result<BTreeSet<String>> {
    let mut people: BTreeSet<String> = home::admins(page.space)?.into_iter().collect();
    people.insert(page.owner.clone());
    Ok(people)
}

pub fn ask(access: &Access, id: Id, input: &AskInput) -> Result<()> {
    let Some(page) = WikiPage::query().filter(WikiPage::ID.eq(id)).first()? else {
        return Ok(());
    };
    if access.page_role(&page)?.is_some() || !is_open(&page)? {
        return Ok(());
    }
    let now = Timestamp::now();
    let words: String = input.words.trim().chars().take(MOST_WORDS).collect();
    let held = AccessRequest::query()
        .filter(AccessRequest::PAGE.eq(id))
        .filter(AccessRequest::PERSON.eq(access.me()))
        .first()?;
    match held {
        Some(held) if held.asked_at > now.minus(AGAIN) => return Ok(()),
        Some(held) => {
            AccessRequest {
                words,
                asked_at: now,
                is_open: true,
                ..held
            }
            .update()?;
        }
        None => {
            AccessRequest::insert(NewAccessRequest {
                page: id,
                person: access.me().to_owned(),
                words,
                asked_at: now,
                is_open: true,
            })?;
        }
    }
    crate::live::text_changed(id)?;
    crate::jobs::work::TELL_DECIDERS.enqueue(&AskedWork {
        page: id,
        person: access.me().to_owned(),
        name: access.actor.name.clone(),
    })
}

pub fn tell_deciders(asked: &AskedWork) -> Result<()> {
    let Some(page) = WikiPage::query()
        .filter(WikiPage::ID.eq(asked.page))
        .first()?
    else {
        return Ok(());
    };
    let mut people = deciders(&page)?;
    people.remove(&asked.person);
    notify::tell(&asked.name, "asks", &page, &page.title, &people)
}

pub fn waiting(access: &Access, page: &WikiPage, role: Role) -> Result<Vec<AskRow>> {
    if role < Role::Edit {
        return Ok(Vec::new());
    }
    let rows = AccessRequest::query()
        .filter(AccessRequest::PAGE.eq(page.id))
        .filter(AccessRequest::IS_OPEN.eq(true))
        .order_by(AccessRequest::ASKED_AT)
        .all()?;
    if rows.is_empty() || !is_open(page)? {
        return Ok(Vec::new());
    }
    let names = Names::of(rows.iter().map(|row| &row.person))?;
    let space = Space::get(page.space)?.name;
    let mut shown = Vec::new();
    for row in rows {
        let missing = missing(access, page, &row.person)?;
        if missing.is_nothing() || !missing.may_be_given(access, page) {
            continue;
        }
        if shown.len() == MOST_SHOWN {
            break;
        }
        shown.push(AskRow {
            id: row.id,
            person: names.name(&row.person),
            words: row.words,
            asked_at: row.asked_at,
            space: missing.space.then(|| space.clone()),
            pages: missing.pages.into_values().collect(),
        });
    }
    Ok(shown)
}

pub fn answer(access: &Access, id: Id, allow: bool) -> Result<()> {
    let request = AccessRequest::get(id)?;
    let page = access.editable(request.page)?.page;
    let missing = missing(access, &page, &request.person)?;
    if !missing.may_be_given(access, &page) {
        return Err(Error::denied());
    }
    if allow && request.is_open {
        missing.let_in(
            access,
            &page,
            (&Party::new("user", &request.person), Role::View),
        )?;
        let person = BTreeSet::from([request.person.clone()]);
        notify::send(access, "opened", &page, &page.title, &person)?;
    }
    AccessRequest {
        is_open: false,
        ..request
    }
    .update()?;
    crate::live::text_changed(page.id)
}

pub fn forget_old() -> Result<()> {
    statement("DELETE FROM access_request WHERE asked_at < $1")
        .bind(Timestamp::now().minus(KEPT))
        .execute()?;
    Ok(())
}
