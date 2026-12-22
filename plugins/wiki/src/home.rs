use acloud::prelude::*;
use acloud::shell::AgendaEntry;

use crate::access::Access;
use crate::names::Names;

#[data]
pub struct Recent {
    pub id: Id,
    pub title: String,
    pub emoji: String,
    pub space: String,
    pub space_id: Id,
    pub at: Timestamp,
    pub editor: Option<String>,
}

type Row = (Id, String, String, String, Id, Timestamp, Option<String>);

fn shown(rows: Vec<Row>) -> Result<Vec<Recent>> {
    let names = Names::of(rows.iter().filter_map(|row| row.6.as_ref()))?;
    let shown = rows.into_iter().map(|row| Recent {
        id: row.0,
        title: row.1,
        emoji: row.2,
        space: row.3,
        space_id: row.4,
        at: row.5,
        editor: row.6.map(|person| names.name(&person)),
    });
    Ok(shown.collect())
}

pub fn visited(access: &Access, limit: i64) -> Result<Vec<Recent>> {
    let rows = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name, s.id, v.visited_at, p.editor
             FROM visit v JOIN wiki_page p ON p.id = v.page JOIN space s ON s.id = p.space
             WHERE v.person = $1 AND p.state = 'current' AND ",
            crate::may_see!(),
            " ORDER BY v.visited_at DESC LIMIT $5"
        ))
        .bind(limit)
        .rows()?;
    shown(rows)
}

pub fn updated(access: &Access, limit: i64) -> Result<Vec<Recent>> {
    let rows = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name, s.id, p.edited_at, p.editor
             FROM wiki_page p JOIN space s ON s.id = p.space
             WHERE p.state = 'current' AND p.published IS NOT NULL AND p.editor <> $1 AND s.archived_at IS NULL AND ",
            crate::may_see!(),
            " ORDER BY p.edited_at DESC, p.id DESC LIMIT $5"
        ))
        .bind(limit)
        .rows()?;
    shown(rows)
}

pub fn starred(access: &Access, limit: i64) -> Result<Vec<Recent>> {
    let rows = access
        .ask(crate::visible!(
            "SELECT p.id, p.title, p.emoji, s.name, s.id, m.created_at, p.editor
             FROM page_mark m JOIN wiki_page p ON p.id = m.page JOIN space s ON s.id = p.space
             WHERE m.person = $1 AND m.kind = 'star' AND p.state = 'current' AND ",
            crate::may_see!(),
            " ORDER BY m.created_at DESC LIMIT $5"
        ))
        .bind(limit)
        .rows()?;
    shown(rows)
}

pub fn drafts(access: &Access, limit: i64) -> Result<Vec<Recent>> {
    let rows = access
        .ask(crate::visible!(
            "SELECT p.id, d.title, p.emoji, s.name, s.id, d.updated_at, p.editor
             FROM draft d JOIN wiki_page p ON p.id = d.page JOIN space s ON s.id = p.space
             WHERE d.person = $1 AND p.state = 'current' AND ",
            crate::may_see!(),
            " ORDER BY d.updated_at DESC LIMIT $5"
        ))
        .bind(limit)
        .rows()?;
    shown(rows)
}

pub fn agenda(start: Timestamp, end: Timestamp, limit: u32) -> Result<Vec<AgendaEntry>> {
    let access = Access::load()?;
    let recent = updated(&access, i64::from(limit.min(5)))?;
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
