use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::access::Access;
use crate::document::{children, link_of, page_id_of};

type Renamed = BTreeMap<(i64, String), String>;

fn renamed(access: &Access, source: Id) -> Result<Renamed> {
    let rows: Vec<(Id, String, String)> = access
        .ask(crate::visible!(
            "SELECT DISTINCT p.id, v.title, p.title
             FROM page_link l JOIN wiki_page p ON p.id = l.target JOIN page_version v ON v.page = p.id
             WHERE l.source = $5 AND v.title <> p.title AND v.title <> '' AND p.title <> '' AND ",
            crate::may_see!(),
            " LIMIT 1000"
        ))
        .bind(source)
        .rows()?;
    let pairs = rows
        .into_iter()
        .map(|(id, old, new)| ((id.get(), old), new));
    Ok(pairs.collect())
}

fn renew(node: &mut Value, names: &Renamed) {
    let page = link_of(node).and_then(page_id_of);
    if let (Some(page), Some(text)) = (page, node["text"].as_str())
        && let Some(new) = names.get(&(page, text.to_owned()))
    {
        node["text"] = json!(new);
    }
    if let Some(children) = node.get_mut("content").and_then(Value::as_array_mut) {
        children.iter_mut().for_each(|child| renew(child, names));
    }
}

fn has_links(node: &Value) -> bool {
    link_of(node).and_then(page_id_of).is_some() || children(node).iter().any(has_links)
}

pub fn current(access: &Access, source: Id, mut doc: Value) -> Result<Value> {
    if !has_links(&doc) {
        return Ok(doc);
    }
    let names = renamed(access, source)?;
    if !names.is_empty() {
        renew(&mut doc, &names);
    }
    Ok(doc)
}
