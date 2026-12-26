use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::language::refuse;
use crate::tables::WikiPage;
use crate::{index, live, notify, rooms};

#[data]
pub struct OwnerInput {
    pub person: String,
}

pub fn change(access: &Access, id: Id, input: &OwnerInput) -> Result<()> {
    let page = access.page(id, Role::Edit)?.page;
    let role = access.require_open_space(page.space, Role::Edit)?;
    if page.owner != access.me() && role < Role::Admin {
        return Err(Error::denied());
    }
    if page.published.is_none() || page.state != "current" || page.is_post {
        return Err(refuse(
            "Only a published page can get another owner",
            "Nur eine veröffentlichte Seite kann den Besitzer wechseln",
        ));
    }
    let theirs = Access::in_space((&input.person, ""), page.space, &[])?;
    if theirs.role_in(page.space) < Some(Role::Edit) {
        return Err(refuse(
            "The new owner must be allowed to edit in this space",
            "Wer die Seite übernimmt, muss in diesem Bereich bearbeiten dürfen",
        ));
    }
    if page.owner == input.person {
        return Ok(());
    }
    statement("UPDATE wiki_page SET owner = $2 WHERE id = $1")
        .bind(id)
        .bind(input.person.clone())
        .execute()?;
    rooms::align(&[id])?;
    index::refresh(&[id])?;
    live::text_changed(id)?;
    let people = BTreeSet::from([input.person.clone()]);
    let page = WikiPage::get(id)?;
    notify::send(access, "owner", &page, &page.title, &people)
}
