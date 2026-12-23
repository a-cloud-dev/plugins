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
