use std::collections::BTreeSet;
use std::time::Duration;

use acloud::db::statement;
use acloud::notifications::Notification;
use acloud::prelude::*;

use crate::access::Access;
use crate::jobs::{DigestWork, work};
use crate::tables::Space;

const PEOPLE_AT_ONCE: i64 = 100;
const MOST_SPACES: usize = 9;
const NAMED: usize = 3;
const A_DAY: Duration = Duration::from_secs(86_400);

type Row = (Id, String, Option<String>);

pub struct Changed {
    space: Id,
    title: String,
    editor: Option<String>,
}

pub fn is_on(me: &str) -> Result<bool> {
    let found: Option<(bool,)> = statement("SELECT EXISTS (SELECT 1 FROM daily WHERE person = $1)")
        .bind(me.to_owned())
        .one()?;
    Ok(found.is_some_and(|(on,)| on))
}

pub fn set(access: &Access, on: bool) -> Result<()> {
    let text = if on {
        "INSERT INTO daily (person) VALUES ($1) ON CONFLICT DO NOTHING"
    } else {
        "DELETE FROM daily WHERE person = $1"
    };
    statement(text).bind(access.me().to_owned()).execute()?;
    Ok(())
}

fn changed(since: Timestamp) -> Result<Vec<Changed>> {
    let rows: Vec<Row> = statement(
        "SELECT p.space, p.title, p.editor FROM wiki_page p JOIN space s ON s.id = p.space
         WHERE p.state = 'current' AND p.published IS NOT NULL AND s.archived_at IS NULL AND p.edited_at > $1
           AND NOT EXISTS (SELECT 1 FROM guard g WHERE g.page = p.id AND g.kind = 'view')
           AND NOT EXISTS (
               SELECT 1 FROM page_version o WHERE o.page = p.id AND o.number = p.published AND o.summary = 'imported:')
         ORDER BY p.edited_at DESC, p.id DESC LIMIT 500",
    )
    .bind(since)
    .rows()?;
    let pages = rows.into_iter().map(|(space, title, editor)| Changed {
        space,
        title,
        editor,
    });
    Ok(pages.collect())
}

fn named(titles: &[&str]) -> String {
    let mut text = titles
        .iter()
        .take(NAMED)
        .map(|title| title.chars().take(60).collect::<String>())
        .collect::<Vec<_>>()
        .join(", ");
    if titles.len() > NAMED {
        text.push_str(&format!(" +{}", titles.len() - NAMED));
    }
    text
}

fn tell(person: &str, pages: &[Changed], open: &BTreeSet<(Id, String)>) -> Result<()> {
    let mut spaces: Vec<Id> = Vec::new();
    let mut titles: Vec<&str> = Vec::new();
    for page in pages {
        let may_see = open.contains(&(page.space, person.to_owned()));
        if !may_see || page.editor.as_deref() == Some(person) {
            continue;
        }
        if !spaces.contains(&page.space) {
            if spaces.len() == MOST_SPACES {
                continue;
            }
            spaces.push(page.space);
        }
        titles.push(&page.title);
    }
    let Some((first, others)) = spaces.split_first() else {
        return Ok(());
    };
    let mut note = Notification::new("daily", Subject::new("space", *first), "/")
        .argument("titles", named(&titles))
        .key("daily");
    for space in others {
        note = note.about(Subject::new("space", *space));
    }
    note.send(&[person.to_owned()])?;
    Ok(())
}

pub fn step(after: Id) -> Result<()> {
    let rows: Vec<(Id, String)> =
        statement("SELECT id, person FROM daily WHERE id > $1 ORDER BY id LIMIT $2")
            .bind(after)
            .bind(PEOPLE_AT_ONCE)
            .rows()?;
    let Some((last, _)) = rows.last() else {
        return Ok(());
    };
    let last = *last;
    let people: Vec<String> = rows.into_iter().map(|(_, person)| person).collect();
    let pages = changed(Timestamp::now().minus(A_DAY))?;
    let spaces: BTreeSet<Id> = pages.iter().map(|page| page.space).collect();
    let mut open = BTreeSet::new();
    for space in spaces {
        let held = Space::item(space).who_may("view", &people)?;
        open.extend(held.into_iter().map(|person| (space, person)));
    }
    for person in &people {
        tell(person, &pages, &open)?;
    }
    work::DIGEST.enqueue(&DigestWork { after: last })
}
