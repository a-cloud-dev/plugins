use std::collections::BTreeSet;
use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;

use crate::access::Access;
use crate::content;
use crate::drafts::{self, SHARED};
use crate::inputs::{PublishInput, RoomInput};
use crate::jobs::PlannedWork;
use crate::language::refuse;
use crate::notify;
use crate::tables::WikiPage;
use crate::together;

const FARTHEST: Duration = Duration::from_secs(366 * 86_400);

fn note(work: &PlannedWork) -> RoomInput {
    RoomInput {
        room: work.page,
        reach: None,
        title: None,
        summary: work.summary.clone(),
        quiet: work.quiet,
    }
}

fn key(page: Id, person: &str) -> String {
    format!("{page}-{person}")
}

pub fn plan(access: &Access, id: Id, at: Timestamp, summary: &str, quiet: bool) -> Result<()> {
    access.editable(id)?;
    let holder = drafts::holder(id, access.me())?;
    let now = Timestamp::now();
    if at <= now || at > now.plus(FARTHEST) {
        return Err(refuse(
            "Choose a time within the next year",
            "Wähle eine Zeit innerhalb des nächsten Jahres",
        ));
    }
    let titled = statement(
        "UPDATE draft SET publish_at = $3 WHERE page = $1 AND person = $2 AND title <> '' AND discarded_at IS NULL",
    )
    .bind(id)
    .bind(holder.to_owned())
    .bind(at)
    .execute()?;
    if titled == 0 {
        return Err(refuse(
            "Write a title and a text first",
            "Schreibe zuerst einen Titel und einen Text",
        ));
    }
    let work = PlannedWork {
        page: id,
        person: access.me().to_owned(),
        name: access.actor.name.clone(),
        at,
        summary: summary.trim().chars().take(500).collect(),
        quiet,
    };
    crate::jobs::work::PUBLISH_PLANNED
        .at(at)
        .key(key(id, holder))
        .enqueue(&work)?;
    crate::live::draft_changed(id)
}

pub fn cancel(access: &Access, id: Id) -> Result<()> {
    access.page(id, crate::access::Role::View)?;
    let holder = drafts::holder(id, access.me())?;
    unplan(id, holder)?;
    crate::jobs::work::PUBLISH_PLANNED.cancel(&key(id, holder))?;
    crate::live::draft_changed(id)
}

fn unplan(page: Id, person: &str) -> Result<()> {
    statement("UPDATE draft SET publish_at = NULL WHERE page = $1 AND person = $2")
        .bind(page)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}

pub fn run(work: &PlannedWork) -> Result<()> {
    let locked: Option<(Id,)> = statement("SELECT id FROM wiki_page WHERE id = $1 FOR UPDATE")
        .bind(work.page)
        .one()?;
    if locked.is_none() {
        return Ok(());
    }
    let holder = drafts::holder(work.page, &work.person)?;
    let draft = drafts::own(work.page, holder)?.filter(|draft| draft.publish_at == Some(work.at));
    let Some(draft) = draft else {
        return Ok(());
    };
    let page = WikiPage::get(work.page)?;
    let access = Access::of_author(&work.person, &work.name, &page)?;
    let may = access.editable(page.id).is_ok();
    let unchanged = page.published.unwrap_or(0) == draft.base_number;
    if !may || !unchanged || content::ready(&draft.title, &draft.doc.0).is_err() {
        unplan(page.id, holder)?;
        let author = BTreeSet::from([work.person.clone()]);
        return notify::tell(&work.name, "waiting", &page, &draft.title, &author);
    }
    if holder == SHARED {
        return together::bring_out(&access, &page, &note(work));
    }
    let publication = PublishInput {
        expected: Some(draft.base_number),
        title: draft.title,
        doc: draft.doc.0,
        summary: work.summary.clone(),
        quiet: work.quiet,
    };
    content::publish(&access, page.id, publication).map(|_| ())
}
