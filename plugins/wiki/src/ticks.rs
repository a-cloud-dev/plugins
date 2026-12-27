use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::access::Access;
use crate::document::text_of;
use crate::tables::{NewTick, WikiPage};
use crate::versions;

const OPEN: &str = "☐";
const DONE: [&str; 2] = ["☑", "☒"];
const MOST_TEXT: usize = 200;

#[data]
pub struct TickInput {
    pub version: i32,
    pub item: usize,
    pub done: bool,
}

pub fn is_done(node: &Value) -> Option<bool> {
    let mark = node["attrs"]["list"]["text"].as_str()?;
    (mark == OPEN || DONE.contains(&mark)).then_some(mark != OPEN)
}

fn find<'a>(node: &'a mut Value, left: &mut usize) -> Option<&'a mut Value> {
    if is_done(node).is_some() {
        if *left == 0 {
            return Some(node);
        }
        *left -= 1;
    }
    let children = node.get_mut("content").and_then(Value::as_array_mut)?;
    children.iter_mut().find_map(|child| find(child, left))
}

pub fn tick(access: &Access, id: Id, input: &TickInput) -> Result<()> {
    access.editable(id)?;
    statement("SELECT id FROM wiki_page WHERE id = $1 FOR UPDATE")
        .bind(id)
        .one::<(Id,)>()?;
    if WikiPage::get(id)?.published != Some(input.version) {
        return Err(Error::conflict(crate::language::pick(
            access.german(),
            "Die Seite wurde inzwischen geändert. Sieh noch einmal nach",
            "The page was changed in the meantime. Look again",
        )));
    }
    let mut version = versions::find(id, input.version)?;
    let mut left = input.item;
    let item = find(&mut version.doc.0, &mut left).ok_or_else(Error::not_found)?;
    if is_done(item) == Some(input.done) {
        return Ok(());
    }
    item["attrs"]["list"]["text"] = json!(if input.done { DONE[0] } else { OPEN });
    let text = text_of(item).chars().take(MOST_TEXT).collect();
    version.update()?;
    crate::tasks::ticked(id, input.item, input.done)?;
    crate::tables::Tick::insert(NewTick {
        page: id,
        version: input.version,
        text,
        is_done: input.done,
        person: access.me().to_owned(),
        created_at: Timestamp::now(),
    })?;
    crate::live::text_changed(id)
}

fn by_text<'a>(node: &'a mut Value, text: &str) -> Option<&'a mut Value> {
    let is_it = is_done(node).is_some() && text_of(node).chars().take(MOST_TEXT).eq(text.chars());
    if is_it {
        return Some(node);
    }
    let children = node.get_mut("content").and_then(Value::as_array_mut)?;
    children.iter_mut().find_map(|child| by_text(child, text))
}

pub fn carry(page: Id, since: Timestamp, doc: &mut Value) -> Result<bool> {
    let rows: Vec<(String, bool)> = statement(
        "SELECT text, is_done FROM tick WHERE page = $1 AND created_at > $2 ORDER BY id LIMIT 1000",
    )
    .bind(page)
    .bind(since)
    .rows()?;
    let mut has_changed = false;
    for (text, done) in rows {
        let Some(item) = by_text(doc, &text) else {
            continue;
        };
        if is_done(item) != Some(done) {
            item["attrs"]["list"]["text"] = json!(if done { DONE[0] } else { OPEN });
            has_changed = true;
        }
    }
    Ok(has_changed)
}
