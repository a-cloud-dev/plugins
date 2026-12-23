use std::collections::BTreeSet;
use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;

use crate::access::Access;
use crate::content;
use crate::inputs::PublishInput;
use crate::jobs::PlannedWork;
use crate::language::refuse;
use crate::notify;
use crate::tables::{Draft, WikiPage};

const FARTHEST: Duration = Duration::from_secs(366 * 86_400);

fn key(page: Id, person: &str) -> String {
    format!("{page}-{person}")
}

pub fn plan(access: &Access, id: Id, at: Timestamp, summary: &str, quiet: bool) -> Result<()> {
    access.editable(id)?;
    let now = Timestamp::now();
    if at <= now || at > now.plus(FARTHEST) {
        return Err(refuse(
            "Choose a time within the next year",
            "Wähle eine Zeit innerhalb des nächsten Jahres",
        ));
    }
    let titled = statement(
        "UPDATE draft SET publish_at = $3 WHERE page = $1 AND person = $2 AND title <> ''",
    )
    .bind(id)
    .bind(access.me().to_owned())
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
        .key(key(id, access.me()))
        .enqueue(&work)
}

pub fn cancel(access: &Access, id: Id) -> Result<()> {
    access.page(id, crate::access::Role::View)?;
    unplan(id, access.me())?;
    crate::jobs::work::PUBLISH_PLANNED.cancel(&key(id, access.me()))?;
    Ok(())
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
    let draft = Draft::query()
        .filter(Draft::PAGE.eq(work.page))
        .filter(Draft::PERSON.eq(work.person.clone()))
        .first()?
        .filter(|draft| draft.publish_at == Some(work.at));
    let Some(draft) = draft else {
        return Ok(());
    };
    let page = WikiPage::get(work.page)?;
    let access = Access::of_author(&work.person, &work.name, &page)?;
    let may = access.editable(page.id).is_ok();
    let unchanged = page.published.unwrap_or(0) == draft.base_number;
    if !may || !unchanged || content::ready(&draft.title, &draft.doc.0).is_err() {
        unplan(page.id, &work.person)?;
        let author = BTreeSet::from([work.person.clone()]);
        return notify::tell(&access, "waiting", &page, &draft.title, &author);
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
