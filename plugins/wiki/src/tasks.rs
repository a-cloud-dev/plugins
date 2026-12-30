use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::{Access, Role};
use crate::document::children;
use crate::names::{Names, PersonRef};
use crate::part::{Part, Turn};
use crate::tables::{NewTask, Task};
use crate::ticks::is_done;

const MOST_TEXT: usize = 300;
const MOST_TASKS: usize = 500;
const MOST_PEOPLE: usize = 100;
const ROWS: i64 = 100;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Found {
    text: String,
    person: Option<String>,
    due: Option<String>,
    is_done: bool,
}

#[data]
#[derive(Default)]
pub struct TaskFilter {
    #[serde(default)]
    pub who: String,
    #[serde(default)]
    pub space: String,
    #[serde(default)]
    pub done: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub due: String,
    #[serde(default)]
    pub day: String,
    #[serde(default)]
    pub page: String,
    #[serde(default)]
    pub below: String,
}

#[data]
pub struct TaskRow {
    pub id: Id,
    pub page: Id,
    pub title: String,
    pub space: String,
    pub version: i32,
    pub item: i32,
    pub text: String,
    pub person: Option<PersonRef>,
    pub due: Option<String>,
    pub done: bool,
    pub editable: bool,
}

type Row = (
    Id,
    Id,
    String,
    String,
    Id,
    i32,
    i32,
    String,
    Option<String>,
    Option<String>,
    bool,
    bool,
    i64,
);

fn read(node: &Value, into: &mut Found) {
    match node["type"].as_str().unwrap_or_default() {
        "text" => into
            .text
            .push_str(node["text"].as_str().unwrap_or_default()),
        "mention" if into.person.is_none() => {
            into.person = node["attrs"]["userId"].as_i64().map(|id| id.to_string());
        }
        "mention" => into
            .text
            .push_str(node["attrs"]["label"].as_str().unwrap_or_default()),
        "due" => {
            let day = node["attrs"]["date"].as_str().filter(|day| !day.is_empty());
            into.due = into.due.take().or_else(|| day.map(str::to_owned));
        }
        _ => {}
    }
    for child in children(node) {
        read(child, into);
    }
}

fn collect(node: &Value, out: &mut Vec<Found>) {
    if let Some(done) = is_done(node) {
        let mut found = Found {
            is_done: done,
            ..Found::default()
        };
        read(node, &mut found);
        let words: Vec<&str> = found.text.split_whitespace().collect();
        found.text = words.join(" ").chars().take(MOST_TEXT).collect();
        out.push(found);
    }
    for child in children(node) {
        collect(child, out);
    }
}

pub fn write(page: Id, doc: &Value, is_first: bool) -> Result<()> {
    if !is_first {
        statement("DELETE FROM task WHERE page = $1")
            .bind(page)
            .execute()?;
    }
    let mut found = Vec::new();
    collect(doc, &mut found);
    let rows = found.into_iter().take(MOST_TASKS).enumerate();
    let named = rows.filter(|(_, one)| !one.text.is_empty() || one.person.is_some());
    let rows: Vec<NewTask> = named
        .map(|(item, one)| {
            Ok(NewTask {
                page,
                item: i32::try_from(item)?,
                text: one.text,
                person: one.person,
                due: one.due,
                is_done: one.is_done,
            })
        })
        .collect::<Result<_>>()?;
    if !rows.is_empty() {
        Task::insert_all(rows)?;
    }
    Ok(())
}

pub fn ticked(page: Id, item: usize, done: bool) -> Result<()> {
    statement("UPDATE task SET is_done = $3 WHERE page = $1 AND item = $2")
        .bind(page)
        .bind(i32::try_from(item)?)
        .bind(done)
        .execute()?;
    Ok(())
}

impl TaskFilter {
    fn days(&self) -> (Option<String>, Option<String>) {
        let today: Option<Timestamp> = format!("{}T00:00:00Z", self.day).parse().ok();
        let day = |after: u64| {
            let day = today?.plus(Duration::from_secs(after * 86_400));
            Some(day.to_string().chars().take(10).collect())
        };
        match self.due.as_str() {
            "late" => (None, day(0)),
            "today" => (day(0), day(1)),
            "week" => (day(0), day(7)),
            _ => (None, None),
        }
    }
}

pub fn screen(access: &Access, filter: &TaskFilter) -> Result<(Vec<TaskRow>, Option<Part>)> {
    let (rows, turn) = Turn::to(&filter.page, ROWS).read(|turn| found(access, filter, turn))?;
    let part = turn.part(rows.len(), rows.first().map_or(0, |row| row.12));
    Ok((shown(access, rows)?, part))
}

pub fn list(access: &Access, filter: &TaskFilter, turn: Turn) -> Result<Vec<TaskRow>> {
    shown(access, found(access, filter, turn)?)
}

fn found(access: &Access, filter: &TaskFilter, turn: Turn) -> Result<Vec<Row>> {
    let person = match filter.who.as_str() {
        "" => access.me(),
        "all" => "",
        someone => someone,
    };
    let (from, before) = filter.days();
    access
        .ask(crate::visible_with!(
            "below AS (
                SELECT id FROM wiki_page WHERE parent = $14
                UNION ALL SELECT p.id FROM wiki_page p JOIN below ON p.parent = below.id)
             SELECT k.id, p.id, p.title, s.name, s.id, p.published, k.item, k.text, k.person, k.due, k.is_done,
                    p.owner = $1 OR p.space IN (SELECT id FROM my_admin) OR NOT EXISTS (
                        SELECT 1 FROM guard g WHERE g.page = p.id AND g.kind = 'edit' AND g.restriction NOT IN (SELECT id FROM my_key)),
                    count(*) OVER ()
             FROM task k JOIN wiki_page p ON p.id = k.page JOIN space s ON s.id = p.space
             WHERE k.is_done = $5 AND ($6 = '' OR k.person = $6) AND ($7 = '' OR s.key = $7)
               AND ($9 = '' OR p.owner = $9) AND ($10::text IS NULL OR k.due >= $10) AND ($11::text IS NULL OR k.due < $11)
               AND (NOT $12 OR k.due IS NULL)
               AND ($13 = '' OR EXISTS (SELECT 1 FROM page_label l WHERE l.page = p.id AND l.label = $13))
               AND ($14::bigint IS NULL OR p.id IN (SELECT id FROM below))
               AND p.published IS NOT NULL AND p.state = 'current' AND s.archived_at IS NULL AND ",
            crate::may_see!(),
            " ORDER BY k.due NULLS LAST, p.edited_at DESC, p.id, k.item LIMIT $8 OFFSET $15"
        ))
        .bind(!filter.done.is_empty())
        .bind(person.to_owned())
        .bind(filter.space.clone())
        .bind(turn.size)
        .bind(filter.author.clone())
        .bind(from)
        .bind(before)
        .bind(filter.due == "none")
        .bind(filter.label.clone())
        .bind(filter.below.parse::<i64>().ok())
        .bind(turn.skip())
        .rows()
}

fn shown(access: &Access, rows: Vec<Row>) -> Result<Vec<TaskRow>> {
    let names = Names::of(rows.iter().filter_map(|row| row.8.as_ref()))?;
    let shown = rows.into_iter().map(|row| TaskRow {
        id: row.0,
        page: row.1,
        title: row.2,
        space: row.3,
        editable: row.11 && access.role_in(row.4) >= Some(Role::Edit),
        version: row.5,
        item: row.6,
        text: row.7,
        person: row.8.map(|person| names.person(&person)),
        due: row.9,
        done: row.10,
    });
    Ok(shown.collect())
}

fn sorted(rows: &[(String,)]) -> Result<Vec<PersonRef>> {
    let names = Names::of(rows.iter().map(|(person,)| person))?;
    let mut shown: Vec<PersonRef> = rows.iter().map(|(id,)| names.person(id)).collect();
    shown.sort_by_key(|person| person.name.to_lowercase());
    Ok(shown)
}

pub fn people(access: &Access) -> Result<Vec<PersonRef>> {
    let rows: Vec<(String,)> = access
        .ask(crate::visible!(
            "SELECT DISTINCT k.person FROM task k JOIN wiki_page p ON p.id = k.page
             WHERE k.person IS NOT NULL AND k.person <> $1 AND p.published IS NOT NULL AND p.state = 'current' AND ",
            crate::may_see!(),
            " LIMIT $5"
        ))
        .bind(i64::try_from(MOST_PEOPLE)?)
        .rows()?;
    sorted(&rows)
}

pub fn authors(access: &Access) -> Result<Vec<PersonRef>> {
    let rows: Vec<(String,)> = access
        .ask(crate::visible!(
            "SELECT DISTINCT p.owner FROM wiki_page p
             WHERE p.id IN (SELECT page FROM task) AND p.published IS NOT NULL AND p.state = 'current' AND ",
            crate::may_see!(),
            " LIMIT $5"
        ))
        .bind(i64::try_from(MOST_PEOPLE)?)
        .rows()?;
    sorted(&rows)
}

#[cfg(test)]
mod tests {
    use acloud::serde_json::json;

    use super::*;

    #[test]
    fn an_item_knows_its_person_and_its_day() {
        let doc = json!({"type": "doc", "content": [
            {"type": "paragraph", "attrs": {"list": {"text": "☑"}}, "content": [{"type": "text", "text": "Old"}]},
            {"type": "paragraph", "attrs": {"list": {"text": "☐"}}, "content": [
                {"type": "mention", "attrs": {"userId": 7, "label": "@Ann"}},
                {"type": "text", "text": " calls "},
                {"type": "mention", "attrs": {"userId": 8, "label": "@Bo"}},
                {"type": "due", "attrs": {"date": "2027-01-05"}}]},
            {"type": "paragraph", "attrs": {"list": {"text": "1."}}, "content": [{"type": "text", "text": "No task"}]}
        ]});
        let mut found = Vec::new();
        collect(&doc, &mut found);
        assert_eq!(found.len(), 2);
        assert!(found[0].is_done);
        assert_eq!(found[1].text, "calls @Bo");
        assert_eq!(found[1].person.as_deref(), Some("7"));
        assert_eq!(found[1].due.as_deref(), Some("2027-01-05"));
    }
}
