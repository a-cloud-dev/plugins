use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access::Visible;
use crate::exports::api::{Issue, NewIssue, Page};
use crate::issue;
use crate::issue::create::{self, Draft};
use crate::issue::rows::{self, IssueRow};
use crate::lookup::Lookup;
use crate::project::{config, directory};
use crate::search::run::{self, Wanted};
use crate::{fail, input, personal, signals};

const MOST: usize = 100;
const TEXT_BYTES: usize = 100 * 1024;

fn converted(rows: Vec<IssueRow>) -> Result<Vec<Issue>> {
    let names = Lookup::of(&rows)?;
    Ok(rows
        .into_iter()
        .map(|r| Issue {
            status: names.status(r.status_id),
            done: r.resolved,
            priority: r.priority.unsigned_abs(),
            href: signals::path(&r.project_key, r.number),
            version: r.updated_at.unsigned_abs(),
            key: r.key,
            project_key: r.project_key,
            title: r.summary,
            due: r.due_date,
            assignee: r.assignee_id,
        })
        .collect())
}

pub fn get_many(keys: &[String]) -> Result<Vec<Issue>> {
    if keys.len() > MOST {
        return Err(fail::invalid(
            "Ask for at most 100 issues at once.",
            "Bitte höchstens 100 Vorgänge auf einmal abfragen.",
        ));
    }
    let mut ids = Vec::new();
    for key in keys {
        if let Some((found, _)) = issue::find_by_key(key)? {
            ids.push(found.id.get());
        }
    }
    converted(rows::load(&ids)?)
}

fn offset_of(cursor: Option<&str>) -> usize {
    cursor.and_then(|c| c.parse().ok()).unwrap_or(0)
}

fn paged(ids: Vec<i64>, offset: usize, limit: usize) -> Result<Page> {
    let next = (ids.len() == limit).then(|| (offset + limit).to_string());
    Ok(Page {
        items: converted(rows::load(&ids)?)?,
        next,
    })
}

pub fn assigned(cursor: Option<&str>, limit: u32) -> Result<Page> {
    let (offset, limit) = (offset_of(cursor), (limit as usize).clamp(1, MOST));
    let visible = Visible::load()?;
    paged(
        personal::assigned_ids(&visible, offset, limit)?,
        offset,
        limit,
    )
}

pub fn search(text: &str, cursor: Option<&str>, limit: u32) -> Result<Page> {
    let (offset, limit) = (offset_of(cursor), (limit as usize).clamp(1, MOST));
    let visible = Visible::load()?;
    let query = if text.trim().is_empty() {
        String::new()
    } else {
        let quoted: String = text
            .trim()
            .chars()
            .take(200)
            .collect::<String>()
            .replace('\\', "\\\\")
            .replace('"', "\\\"");
        format!("text ~ \"{quoted}\" or key = \"{quoted}\"")
    };
    let wanted = Wanted {
        query: &query,
        offset,
        limit,
    };
    let (ids, _) = run::ids(&wanted, &visible)?;
    paged(ids, offset, limit)
}

pub fn document(text: &str) -> Result<acloud::serde_json::Value> {
    if text.len() > TEXT_BYTES {
        return Err(fail::invalid(
            "This text is too large.",
            "Dieser Text ist zu groß.",
        ));
    }
    let paragraphs: Vec<_> = text
        .lines()
        .map(|line| {
            let content = match line.is_empty() {
                true => json!([]),
                false => json!([{"type": "text", "text": line}]),
            };
            json!({"type": "paragraph", "content": content})
        })
        .collect();
    Ok(json!({"type": "doc", "content": paragraphs}))
}

pub fn create(wanted: NewIssue) -> Result<Issue> {
    let project = directory::resolve(&wanted.project_key)?;
    let types = config::types(project)?;
    let kind = types
        .iter()
        .find(|t| ["Task", "Aufgabe"].contains(&t.name.as_str()))
        .or_else(|| types.iter().find(|t| t.level > 0))
        .ok_or_else(fail::not_found)?;
    let text = wanted.text.unwrap_or_default();
    let description = match text.is_empty() {
        true => None,
        false => Some(document(&text)?),
    };
    let draft = Draft {
        type_id: kind.id.get(),
        summary: input::name(&wanted.title, 255)?,
        description,
        ..Draft::default()
    };
    let made = create::create(project, &draft)?;
    converted(vec![rows::one(made.issue.id.get())?])?
        .pop()
        .ok_or_else(fail::not_found)
}
