use acloud::prelude::*;
use acloud::search::{self, Batch, Entry};

use crate::tables::Form;

const MOST_TITLE: usize = 300;
const MOST_TEXT: usize = 8000;
const AT_ONCE: u32 = 50;

#[acloud::search_source]
fn findable(after: Option<String>, limit: u32) -> acloud::Result<Batch> {
    everything(after, limit)
}

fn fitting(text: &str, bytes: usize) -> String {
    text[..text.floor_char_boundary(bytes)].to_owned()
}

fn keys(form: Id) -> [String; 2] {
    [format!("form-{form}"), format!("fill-{form}")]
}

fn words(form: &Form) -> String {
    let mut words = vec![form.head.intro.clone()];
    for item in &form.paper.items {
        words.push(item.title.clone());
        words.push(item.hint.clone());
        words.extend(item.options.iter().map(|option| option.text.clone()));
    }
    words.retain(|part| !part.trim().is_empty());
    words.join("\n")
}

fn entries(form: &Form) -> Vec<Entry> {
    if form.deleted_at.is_some() || form.title.trim().is_empty() {
        return Vec::new();
    }
    let [made, filled] = keys(form.id);
    let title = fitting(&form.title, MOST_TITLE);
    let mut entries = vec![Entry {
        id: made,
        about: vec![Subject::new("form", form.id)],
        title: title.clone(),
        text: fitting(&words(form), MOST_TEXT),
        path: format!("/forms/{}", form.id),
        changed_at: form.edited_at,
    }];
    if form.state == "open" {
        entries.push(Entry {
            id: filled,
            about: vec![Subject::new("sheet", form.id)],
            title,
            text: fitting(&form.head.intro, MOST_TEXT),
            path: format!("/f/{}", form.id),
            changed_at: form.edited_at,
        });
    }
    entries
}

pub fn write(form: &Form) -> Result<()> {
    let found = entries(form);
    let mut gone = keys(form.id).to_vec();
    gone.retain(|key| found.iter().all(|entry| entry.id != *key));
    if !gone.is_empty() {
        search::remove(&gone)?;
    }
    if !found.is_empty() {
        search::put(&found)?;
    }
    Ok(())
}

pub fn forget(form: Id) -> Result<()> {
    search::remove(&keys(form))
}

fn everything(after: Option<String>, limit: u32) -> Result<Batch> {
    let after: i64 = after.and_then(|id| id.parse().ok()).unwrap_or(0);
    let limit = (limit / 2).clamp(1, AT_ONCE);
    let forms = Form::query()
        .filter(Form::ID.gt(Id::from(after)))
        .filter(Form::DELETED_AT.is_null())
        .order_by("id")
        .page(Page { offset: 0, limit })
        .all()?;
    let is_full = forms.len() == limit as usize;
    let next = forms.last().filter(|_| is_full);
    Ok(Batch {
        next: next.map(|form| form.id.to_string()),
        entries: forms.iter().flat_map(entries).collect(),
    })
}
