use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use crate::source::fresh;

const SHOWN: i64 = 60_000;

#[data]
pub struct Page {
    pub number: i64,
    pub text: String,
    pub scanned: bool,
    pub unread: bool,
}

#[data]
pub struct Text {
    pub pages: Vec<Page>,
    pub more: Option<i64>,
}

pub fn text(document: i64, from: i64) -> Result<Text> {
    let held = statement(
        r#"SELECT w."id", w."file" FROM "document" d JOIN "place" p ON p."id" = d."place"
           JOIN "paper" w ON w."id" = d."paper"
           WHERE d."id" = $1 AND d."person" = $2 AND p."person" = $2
             AND (NOT p."mixed" OR p."checked" > $3)"#,
    )
    .bind(document)
    .bind(me()?.id)
    .bind(fresh())
    .one::<(i64, String)>()?;
    let (paper, file) = held.ok_or_else(Error::not_found)?;
    files::get(&file)?;
    let mut rows: Vec<(i64, String, String)> = statement(
        r#"SELECT "number", "text", "state" FROM (
               SELECT "number", "text", "state",
                      sum(length("text")) OVER (ORDER BY "number") - length("text") AS "before"
               FROM "sheet" WHERE "paper" = $1 AND "number" >= $2) s
           WHERE "before" < $3 ORDER BY "number" LIMIT 101"#,
    )
    .bind(paper)
    .bind(from)
    .bind(SHOWN)
    .rows()?;
    let last = statement(r#"SELECT max("number") FROM "sheet" WHERE "paper" = $1"#)
        .bind(paper)
        .one::<(Option<i64>,)>()?;
    rows.truncate(100);
    let next = rows.last().map_or(from, |(number, _, _)| number + 1);
    let is_more = last.is_some_and(|(last,)| last.is_some_and(|last| last >= next));
    Ok(Text {
        more: is_more.then_some(next),
        pages: rows
            .into_iter()
            .map(|(number, text, state)| Page {
                number: number + 1,
                text,
                scanned: matches!(state.as_str(), "read" | "scan"),
                unread: state == "failed",
            })
            .collect(),
    })
}
