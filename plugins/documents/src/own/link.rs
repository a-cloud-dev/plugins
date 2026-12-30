use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use super::field::{Sort, one};
use crate::shelf::{Wanted, about, find};
use crate::source::{fresh, is_missing};
use crate::words::Words;

const MOST: i64 = 50;
const OFFERED: usize = 20;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Linked {
    pub field: i64,
    pub id: i64,
    pub name: String,
    pub date: String,
    pub sender: Option<i64>,
    pub named: Option<String>,
}

fn may_see(file: &str) -> Result<bool> {
    match files::get(file) {
        Ok(_) => Ok(true),
        Err(error) if is_missing(&error) => Ok(false),
        Err(error) => Err(error),
    }
}

fn own(person: &str, id: i64) -> Result<()> {
    let found = statement(
        r#"SELECT w."file" FROM "document" d JOIN "place" p ON p."id" = d."place"
           JOIN "paper" w ON w."id" = d."paper"
           WHERE d."id" = $1 AND d."person" = $2 AND p."person" = $2
             AND (NOT p."mixed" OR p."checked" > $3)"#,
    )
    .bind(id)
    .bind(person.to_owned())
    .bind(fresh())
    .one::<(String,)>()?;
    match found {
        Some((file,)) if may_see(&file)? => Ok(()),
        _ => Err(Error::not_found()),
    }
}

fn with_names(mut found: Vec<Linked>) -> Result<Vec<Linked>> {
    let mut known = about(&found.iter().map(|one| one.id).collect::<Vec<_>>())?;
    for one in &mut found {
        one.named = known.remove(&one.id).and_then(|about| about.named);
    }
    Ok(found)
}

pub fn links(document: i64) -> Result<Vec<Linked>> {
    let person = me()?.id;
    own(&person, document)?;
    let rows: Vec<(i64, i64, String, String, String, Option<i64>)> = statement(
        r#"SELECT k."field", d."id", w."file", w."name",
                  coalesce(CASE WHEN strpos(d."settled", 'd') > 0 THEN d."date" ELSE w."day" END,
                           to_char(w."changed", 'YYYY-MM-DD')),
                  CASE WHEN strpos(d."settled", 's') > 0 THEN d."sender" ELSE d."guessed_sender" END
           FROM "link" k JOIN "document" d
               ON d."id" = CASE WHEN k."document" = $1 THEN k."other" ELSE k."document" END
           JOIN "place" p ON p."id" = d."place" JOIN "paper" w ON w."id" = d."paper"
           WHERE (k."document" = $1 OR k."other" = $1) AND d."person" = $2 AND p."person" = $2
             AND (NOT p."mixed" OR p."checked" > $3)
           ORDER BY 5 DESC, d."id" LIMIT $4"#,
    )
    .bind(document)
    .bind(person)
    .bind(fresh())
    .bind(MOST * 2)
    .rows()?;
    let mut links = Vec::new();
    for (field, id, file, name, date, sender) in rows {
        if may_see(&file)? {
            links.push(Linked {
                field,
                id,
                name,
                date,
                sender,
                named: None,
            });
        }
    }
    with_names(links)
}

pub fn link(document: i64, field: i64, other: i64, is_on: bool) -> Result<()> {
    let person = me()?.id;
    if one(&person, field)?.sort != Sort::Link || document == other {
        return Err(Error::invalid("this does not fit the field"));
    }
    own(&person, document)?;
    own(&person, other)?;
    let (low, high) = (document.min(other), document.max(other));
    if !is_on {
        return statement(
            r#"DELETE FROM "link" WHERE "field" = $1 AND "document" = $2 AND "other" = $3"#,
        )
        .bind(field)
        .bind(low)
        .bind(high)
        .execute()
        .map(|_| ());
    }
    let many = statement(
        r#"SELECT count(*) FROM "link" WHERE "document" IN ($1, $2) OR "other" IN ($1, $2)"#,
    )
    .bind(low)
    .bind(high)
    .one::<(i64,)>()?;
    if many.is_some_and(|(many,)| many >= MOST) {
        return Err(Error::invalid("there are 50 links already"));
    }
    statement(
        r#"INSERT INTO "link" ("field", "document", "other") VALUES ($1, $2, $3)
           ON CONFLICT ("field", "document", "other") DO NOTHING"#,
    )
    .bind(field)
    .bind(low)
    .bind(high)
    .execute()
    .map(|_| ())
}

pub fn linkable(document: i64, words: &str) -> Result<Vec<Linked>> {
    let wanted = Wanted {
        words: words.to_owned(),
        ..Wanted::default()
    };
    let mut offered = Vec::new();
    for hit in find(&me()?.id, &wanted, &Words::of(words))? {
        if offered.len() == OFFERED {
            break;
        }
        if hit.id != document && may_see(&hit.file)? {
            offered.push(Linked {
                field: 0,
                id: hit.id,
                name: hit.name,
                date: hit.date,
                sender: hit.sender,
                named: None,
            });
        }
    }
    with_names(offered)
}
