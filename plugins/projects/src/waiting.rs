use std::collections::HashSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::{self, Visible};
use crate::dates::{self, DAY};
use crate::issue::rows;
use crate::names::Names;
use crate::rich;

const LOOKED_BACK: i64 = 30;
const LOOKED_AT: i64 = 200;
const SHOWN: usize = 8;
const EXCERPT: usize = 160;

#[acloud::data]
pub struct Waiting {
    pub id: i64,
    pub key: String,
    pub project: String,
    pub summary: String,
    pub author: Option<String>,
    pub text: String,
    pub at: i64,
    pub mentioned: bool,
}

struct Said {
    id: i64,
    issue: i64,
    project: i64,
    author: String,
    text: String,
    body: Json<Value>,
    at: i64,
    audience: Option<i32>,
    is_mine: bool,
}

type Row = (
    i64,
    i64,
    i64,
    String,
    String,
    Json<Value>,
    i64,
    Option<i32>,
    bool,
);

const UNANSWERED: &str = concat!(
    r#"SELECT c."id", i."id", i."project_id", c."author_id", c."body_text", c."body", c."created_at", c."audience",
      coalesce(i."assignee_id" = $2, FALSE)
    FROM "comment" c JOIN "issue" i ON i."id" = c."issue_id"
    WHERE c."created_at" >= $3 AND c."author_id" <> $2 AND i."archived_at" IS NULL
      AND NOT c."imported"
      AND (i."assignee_id" = $2 AND i."resolved_at" IS NULL OR c."body_text" LIKE '%@%')
      AND NOT EXISTS (SELECT 1 FROM "comment" o WHERE o."issue_id" = i."id" AND o."author_id" = $2 AND o."id" > c."id")
      AND i."project_id" = ANY(cast(replace(replace(cast($1 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("i", "$1"),
    r#" ORDER BY c."id" DESC LIMIT $4"#
);

fn said(visible: &Visible, person: &str) -> Result<Vec<Said>> {
    let rows: Vec<Row> = acloud::db::statement(UNANSWERED)
        .bind(visible.sight())
        .bind(person.to_owned())
        .bind(dates::now() - LOOKED_BACK * DAY)
        .bind(LOOKED_AT)
        .rows()?;
    let one = |(id, issue, project, author, text, body, at, audience, is_mine): Row| Said {
        id,
        issue,
        project,
        author,
        text,
        body,
        at,
        audience,
        is_mine,
    };
    Ok(rows.into_iter().map(one).collect())
}

fn excerpt(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if line.chars().count() <= EXCERPT {
        return line;
    }
    let kept: String = line.chars().take(EXCERPT).collect();
    format!("{}…", kept.trim_end())
}

pub fn list(visible: &Visible) -> Result<Vec<Waiting>> {
    let person = access::person();
    let mut held = said(visible, &person)?;
    if held.is_empty() {
        return Ok(Vec::new());
    }
    let me = Names::load([person.clone()])?.get(&person);
    let me = me.map(|name| rich::simplified(&name)).unwrap_or_default();
    let is_named = |one: &Said| {
        let names = rich::named(&one.body.0).unwrap_or_default();
        names.iter().any(|name| rich::simplified(name) == me)
    };
    let mut issues = HashSet::new();
    held.retain(|one| {
        let is_open = one.audience.is_none_or(|least| {
            visible
                .level(one.project)
                .is_some_and(|level| level as i32 >= least)
        });
        is_open && (one.is_mine || is_named(one)) && issues.insert(one.issue)
    });
    held.truncate(SHOWN);
    let names = Names::load(held.iter().map(|one| one.author.clone()))?;
    let rows = rows::load(&held.iter().map(|one| one.issue).collect::<Vec<_>>())?;
    Ok(held
        .into_iter()
        .filter_map(|one| {
            let row = rows.iter().find(|row| row.id == one.issue)?;
            Some(Waiting {
                id: one.id,
                key: row.key.clone(),
                project: row.project_key.clone(),
                summary: row.summary.clone(),
                author: names.get(&one.author),
                mentioned: is_named(&one),
                text: excerpt(&one.text),
                at: one.at,
            })
        })
        .collect())
}
