use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::draft;
use super::people::People;
use super::sheet::{self, Sheet};
use crate::tables::NewComment;
use crate::{access, dates, rich};

const MOST: usize = 100;
const LONGEST_NAME: usize = 60;
const ACCOUNT: usize = 20;

pub struct Said {
    body: Value,
    text: String,
    at: i64,
}

fn heading(name: &str, day: Option<&str>) -> Option<String> {
    let is_number = name.len() >= ACCOUNT && name.chars().all(|c| c.is_ascii_hexdigit());
    let is_plain = !name.is_empty() && !name.contains(':') && !is_number;
    let is_name = is_plain && name.chars().count() <= LONGEST_NAME;
    let parts = [is_name.then_some(name), day];
    let told: Vec<&str> = parts.into_iter().flatten().collect();
    (!told.is_empty()).then(|| told.join(", "))
}

fn one(sheet: &Sheet, people: &People, cell: &str) -> Option<Said> {
    let mut parts = cell.splitn(3, ';');
    let (day, name, rest) = (parts.next(), parts.next(), parts.next());
    let day = day.and_then(|day| sheet::date(day).ok());
    let at = cell.split(';').next().and_then(sheet::moment);
    let (name, words) = match (&day, name, rest) {
        (Some(_), Some(name), Some(rest)) => (people.name(name.trim()), rest),
        _ => ("", cell),
    };
    let day = day.filter(|_| rest.is_some());
    let mut body = draft::document(sheet, words)?;
    if let (Some(told), Some(blocks)) = (
        heading(name, day.as_deref()),
        body["content"].as_array_mut(),
    ) {
        let told = json!({"type": "text", "text": told, "marks": [{"type": "italic"}]});
        blocks.insert(0, json!({"type": "paragraph", "content": [told]}));
    }
    let at = at.filter(|_| day.is_some());
    Some(Said {
        text: rich::plain_text(&body).ok()?,
        body,
        at: at.unwrap_or_else(dates::now),
    })
}

pub fn read(sheet: &Sheet, people: &People, row: usize) -> Vec<Said> {
    let mut found: Vec<Said> = sheet
        .all(row, "comment")
        .filter_map(|cell| one(sheet, people, cell))
        .collect();
    found.sort_by_key(|said| said.at);
    let old = found.len().saturating_sub(MOST);
    found.split_off(old)
}

impl Said {
    pub fn comment(self, issue: i64) -> NewComment {
        NewComment {
            issue_id: issue,
            author_id: access::person(),
            body: Json(self.body),
            body_text: self.text,
            created_at: self.at,
            edited_at: None,
            audience: None,
            answers_id: None,
            imported: true,
        }
    }
}
