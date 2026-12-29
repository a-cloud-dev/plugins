use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::shell::AgendaEntry;

use crate::access::Access;
use crate::names::Names;
use crate::part::Turn;
use crate::tables::Space;
use crate::versions::RESTORED;

#[data]
pub struct Recent {
    pub id: Id,
    pub title: String,
    pub emoji: String,
    pub space: String,
    pub space_id: Id,
    pub at: Timestamp,
    pub editor: Option<String>,
    pub seen: Option<i32>,
    pub version: i32,
    pub summary: String,
}

pub type Row = (
    Id,
    String,
    String,
    String,
    Id,
    Timestamp,
    Option<String>,
    i64,
);
type News = (
    Id,
    String,
    String,
    String,
    Id,
    Timestamp,
    Option<String>,
    Option<i32>,
    i32,
    String,
);

const MOST_KEEPERS: usize = 6;
const MONTH: Duration = Duration::from_secs(30 * 86_400);

pub fn shown(rows: Vec<Row>) -> Result<Vec<Recent>> {
    let names = Names::of(rows.iter().filter_map(|row| row.6.as_ref()))?;
    let shown = rows.into_iter().map(|row| Recent {
        id: row.0,
        title: row.1,
        emoji: row.2,
        space: row.3,
        space_id: row.4,
        at: row.5,
        editor: row.6.map(|person| names.name(&person)),
        seen: None,
        version: 0,
        summary: String::new(),
    });
    Ok(shown.collect())
}

pub fn visited(access: &Access, turn: Turn) -> Result<Vec<Row>> {
    access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name, s.id, v.visited_at, p.editor, count(*) OVER ()
             FROM visit v JOIN wiki_page p ON p.id = v.page JOIN space s ON s.id = p.space
             WHERE v.person = $1 AND p.state = 'current' AND ",
            crate::may_see!(),
            " ORDER BY v.visited_at DESC LIMIT $5 OFFSET $6"
        ))
        .bind(turn.size)
        .bind(turn.skip())
        .rows()
}

pub fn news(access: &Access, limit: i64) -> Result<Vec<Recent>> {
    let rows: Vec<News> = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name, s.id, p.edited_at, p.editor,
                    (SELECT max(o.number) FROM page_version o WHERE o.page = p.id AND o.created_at <= seen.visited_at),
                    p.published,
                    coalesce((SELECT o.summary FROM page_version o WHERE o.page = p.id AND o.number = p.published), '')
             FROM wiki_page p JOIN space s ON s.id = p.space
             LEFT JOIN visit seen ON seen.page = p.id AND seen.person = $1
             WHERE p.state = 'current' AND p.published IS NOT NULL AND s.archived_at IS NULL
               AND p.edited_at > $6 AND NOT EXISTS (
                   SELECT 1 FROM page_version o WHERE o.page = p.id AND o.number = p.published AND o.summary = 'imported:')
               AND (p.editor <> $1 OR (p.id, p.published) IN (
                   SELECT o.page, o.number FROM version_author w JOIN page_version o ON o.id = w.version WHERE w.person <> $1))
               AND (seen.id IS NULL OR seen.visited_at < p.edited_at) AND ",
            crate::may_see!(),
            " ORDER BY p.edited_at DESC, p.id DESC LIMIT $5"
        ))
        .bind(limit)
        .bind(Timestamp::now().minus(MONTH))
        .rows()?;
    let names = Names::of(rows.iter().filter_map(|row| row.6.as_ref()))?;
    let shown = rows.into_iter().map(|row| Recent {
        id: row.0,
        title: row.1,
        emoji: row.2,
        space: row.3,
        space_id: row.4,
        at: row.5,
        editor: row.6.map(|person| names.name(&person)),
        seen: row.7.filter(|seen| *seen < row.8),
        version: row.8,
        summary: Some(row.9)
            .filter(|note| !note.starts_with(RESTORED))
            .unwrap_or_default(),
    });
    Ok(shown.collect())
}

pub fn changed(access: &Access, space: Id, without: Id, limit: i64) -> Result<Vec<Recent>> {
    let rows = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name, s.id, p.edited_at, p.editor, 0::bigint
             FROM wiki_page p JOIN space s ON s.id = p.space
             WHERE p.space = $6 AND p.id <> $7 AND p.state = 'current' AND p.published IS NOT NULL AND ",
            crate::may_see!(),
            " ORDER BY p.edited_at DESC, p.id DESC LIMIT $5"
        ))
        .bind(limit)
        .bind(space)
        .bind(without)
        .rows()?;
    shown(rows)
}

pub fn admins(space: Id) -> Result<Vec<String>> {
    let item = Space::item(space);
    let rows: Vec<(String,)> = statement(
        "SELECT owner FROM (
             SELECT owner, 0 AS place FROM space WHERE id = $1
             UNION ALL SELECT owner, 1 FROM (
                 SELECT owner, count(*) AS pages FROM wiki_page WHERE space = $1 AND state = 'current'
                 GROUP BY owner ORDER BY pages DESC, owner LIMIT 50) most) found
         GROUP BY owner ORDER BY min(place), owner",
    )
    .bind(space)
    .rows()?;
    let people: Vec<String> = rows.into_iter().map(|(person,)| person).collect();
    let mut held = item.who_may("share", &people)?;
    held.sort_by_key(|person| people.iter().position(|one| one == person));
    Ok(held)
}

pub fn keepers(space: Id) -> Result<Vec<String>> {
    let mut held = admins(space)?;
    held.truncate(MOST_KEEPERS);
    let names = Names::of(held.iter())?;
    Ok(held.iter().map(|person| names.name(person)).collect())
}

pub fn is_begun(access: &Access) -> Result<bool> {
    let found: Option<(bool,)> = access
        .ask(crate::visible!(
            "SELECT EXISTS (SELECT 1 FROM wiki_page p JOIN space s ON s.id = p.space
             WHERE p.id IS DISTINCT FROM s.home_page AND p.state = 'current' AND ",
            crate::may_see!(),
            ")"
        ))
        .one()?;
    Ok(found.is_some_and(|(begun,)| begun))
}

pub fn starred(access: &Access, turn: Turn) -> Result<Vec<Row>> {
    access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name, s.id, m.created_at, p.editor, count(*) OVER ()
             FROM page_mark m JOIN wiki_page p ON p.id = m.page JOIN space s ON s.id = p.space
             WHERE m.person = $1 AND m.kind = 'star' AND p.state = 'current' AND ",
            crate::may_see!(),
            " ORDER BY m.created_at DESC LIMIT $5 OFFSET $6"
        ))
        .bind(turn.size)
        .bind(turn.skip())
        .rows()
}

pub fn drafts(access: &Access, turn: Turn) -> Result<Vec<Row>> {
    access
        .ask(crate::visible!(
            "SELECT p.id, d.title, p.emoji, s.name, s.id, d.updated_at, p.editor, count(*) OVER ()
             FROM draft d JOIN wiki_page p ON p.id = d.page JOIN space s ON s.id = p.space
             WHERE (d.person = $1 OR (d.person = '' AND d.writers @> to_jsonb($1::text)))
               AND d.discarded_at IS NULL AND p.state = 'current' AND ",
            crate::may_see!(),
            " ORDER BY d.updated_at DESC LIMIT $5 OFFSET $6"
        ))
        .bind(turn.size)
        .bind(turn.skip())
        .rows()
}

pub fn agenda(start: Timestamp, end: Timestamp, limit: u32) -> Result<Vec<AgendaEntry>> {
    let access = Access::load()?;
    let recent = news(&access, i64::from(limit.min(5)))?;
    let lines = recent
        .into_iter()
        .filter(|page| page.at >= start && page.at < end)
        .map(|page| AgendaEntry {
            about: Subject::new("space", page.space_id),
            title: page.title,
            detail: page.space,
            path: format!("/pages/{}", page.id),
            starts_at: None,
        });
    Ok(lines.collect())
}
