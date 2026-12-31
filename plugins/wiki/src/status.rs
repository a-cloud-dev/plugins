use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::language::refuse;

const COLOURS: [&str; 6] = ["gray", "blue", "green", "amber", "red", "violet"];
const MOST_TEXT: usize = 24;

#[data]
#[derive(Clone)]
pub struct Status {
    pub text: String,
    pub colour: String,
}

pub fn set(access: &Access, page: Id, wanted: &Status) -> Result<()> {
    access.editable(page)?;
    let text = wanted.text.trim();
    if text.is_empty() {
        statement("DELETE FROM page_status WHERE page = $1")
            .bind(page)
            .execute()?;
        return crate::live::text_changed(page);
    }
    if text.chars().count() > MOST_TEXT || !COLOURS.contains(&wanted.colour.as_str()) {
        return Err(refuse(
            "A status is at most 24 letters long",
            "Ein Status hat höchstens 24 Zeichen",
        ));
    }
    statement(
        "INSERT INTO page_status (page, text, colour) VALUES ($1, $2, $3)
         ON CONFLICT (page) DO UPDATE SET text = excluded.text, colour = excluded.colour",
    )
    .bind(page)
    .bind(text.to_owned())
    .bind(wanted.colour.clone())
    .execute()?;
    crate::live::text_changed(page)
}

pub fn of(page: Id) -> Result<Option<Status>> {
    let row: Option<(String, String)> =
        statement("SELECT text, colour FROM page_status WHERE page = $1")
            .bind(page)
            .one()?;
    Ok(row.map(|(text, colour)| Status { text, colour }))
}

pub fn known(access: &Access, space: Id) -> Result<Vec<Status>> {
    access.require_space(space, Role::Edit)?;
    let rows: Vec<(String, String)> = access
        .ask(crate::visible!(
            "SELECT u.text, min(u.colour) FROM page_status u JOIN wiki_page p ON p.id = u.page
             WHERE p.space = $5 AND p.state = 'current' AND left(u.text, 1) <> ':' AND ",
            crate::may_see!(),
            " GROUP BY u.text ORDER BY count(*) DESC, lower(u.text) COLLATE \"C\" LIMIT 12"
        ))
        .bind(space)
        .rows()?;
    let known = rows
        .into_iter()
        .map(|(text, colour)| Status { text, colour });
    Ok(known.collect())
}
