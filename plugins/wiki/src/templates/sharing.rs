use acloud::db::statement;
use acloud::prelude::*;

use super::{TemplateRow, in_space};
use crate::access::{Access, Role};
use crate::tables::Template;

pub type Row = (Id, String, String, String, bool);

pub fn shown(rows: Vec<Row>, group: &str) -> Vec<TemplateRow> {
    let shown = rows
        .into_iter()
        .map(|(id, title, emoji, description, shared)| TemplateRow {
            id: format!("custom:{id}"),
            group: group.to_owned(),
            title,
            emoji,
            description,
            custom: Some(id),
            shared,
        });
    shown.collect()
}

pub fn from_elsewhere(space: Id) -> Result<Vec<TemplateRow>> {
    let rows: Vec<Row> = statement(
        "SELECT t.id, t.title, t.emoji, t.description, TRUE
         FROM template t JOIN space s ON s.id = t.space
         WHERE t.shared_at IS NOT NULL AND t.space <> $1 AND s.archived_at IS NULL
         ORDER BY lower(t.title) COLLATE \"C\", t.id LIMIT 200",
    )
    .bind(space)
    .rows()?;
    Ok(shown(rows, "all"))
}

pub fn usable(space: Id, id: Id) -> Result<Template> {
    let found = Template::get(id)?;
    if found.space == space {
        return Ok(found);
    }
    let open: Option<(bool,)> = statement(
        "SELECT t.shared_at IS NOT NULL AND s.archived_at IS NULL
         FROM template t JOIN space s ON s.id = t.space WHERE t.id = $1",
    )
    .bind(id)
    .one()?;
    match open {
        Some((true,)) => Ok(found),
        _ => Err(Error::not_found()),
    }
}

pub fn require_change(access: &Access, template: &Template) -> Result<()> {
    let need = match template.shared_at {
        Some(_) => Role::Admin,
        None => Role::Edit,
    };
    access.require_space(template.space, need).map(drop)
}

pub fn set(access: &Access, (space, id): (Id, Id), on: bool) -> Result<()> {
    access.require_open_space(space, Role::Admin)?;
    let found = in_space(space, id)?;
    Template {
        shared_at: on.then(Timestamp::now),
        ..found
    }
    .update()?;
    Ok(())
}
