use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::{Filler, MOST_BYTES, label_of};
use crate::access::{Access, Role};
use crate::blocks::{app, h, key_of, link, p};
use crate::document::{self, PAGE_PREFIX};
use crate::language::pick;
use crate::tables::WikiPage;

pub fn words(key: &str, german: bool) -> String {
    let (kind, rest) = key.split_once(':').unwrap_or((key, ""));
    match kind {
        "children" => pick(german, "Unterseiten", "Child pages").to_owned(),
        "tasks" => pick(german, "Offene Aufgaben", "Open tasks").to_owned(),
        "mine" => pick(german, "Meine offenen Aufgaben", "My open tasks").to_owned(),
        "late" => pick(german, "Überfällige Aufgaben", "Overdue tasks").to_owned(),
        "below" => pick(
            german,
            "Offene Aufgaben auf den Seiten darunter",
            "Open tasks on the pages below",
        )
        .to_owned(),
        "todo" => format!(
            "{}: #{}",
            pick(german, "Offene Aufgaben", "Open tasks"),
            label_of(rest)
        ),
        "posts" => pick(german, "Neues im Blog", "Latest blog posts").to_owned(),
        "recent" => pick(german, "Zuletzt geändert", "Recently changed").to_owned(),
        "label" => format!("#{}", label_of(rest)),
        _ => String::new(),
    }
}

type Swap<'a> = dyn FnMut(&str) -> Result<Vec<Value>> + 'a;

fn swap(node: &mut Value, with: &mut Swap) -> Result<()> {
    let Some(inside) = node.get_mut("content").and_then(Value::as_array_mut) else {
        return Ok(());
    };
    let mut kept = Vec::with_capacity(inside.len());
    for mut child in inside.drain(..) {
        match key_of(&child) {
            Some(key) => kept.extend(with(key)?),
            None => {
                swap(&mut child, with)?;
                kept.push(child);
            }
        }
    }
    *inside = kept;
    Ok(())
}

pub fn named(mut doc: Value, german: bool) -> Result<Value> {
    swap(&mut doc, &mut |key| Ok(vec![p(&words(key, german))]))?;
    Ok(doc)
}

fn linked(title: &str, path: &str, note: &str) -> Value {
    let page = path.trim_start_matches("/pages/");
    let mut line = vec![link(title, &format!("{PAGE_PREFIX}{page}"))];
    if !note.is_empty() {
        line.push(json!({"type": "text", "text": format!(" · {note}")}));
    }
    json!({"type": "paragraph", "content": line})
}

pub fn written(access: &Access, page: &WikiPage, mut doc: Value) -> Result<Value> {
    let mut filler = Filler {
        access,
        page,
        room: MOST_BYTES,
    };
    let german = access.german();
    swap(&mut doc, &mut |key| {
        let Some(fill) = filler.fill(key)?.filter(|fill| fill.is_there) else {
            return Ok(vec![p(&words(key, german))]);
        };
        if key.starts_with("include:") {
            let text = fill.doc.as_ref().map_or(&[][..], document::children);
            let head = fill
                .links
                .iter()
                .map(|one| linked(&one.title, &one.path, ""));
            return Ok(head.chain(text.iter().cloned()).collect());
        }
        let lines = fill.links.iter().map(|one| {
            let mut line = linked(&one.title, &one.path, &one.note);
            line["attrs"] = json!({"list": {"level": 0, "kind": "bullet", "text": "•"}});
            line
        });
        Ok([h(3, &words(key, german))]
            .into_iter()
            .chain(lines)
            .collect())
    })?;
    Ok(doc)
}

pub fn portable(access: &Access, mut doc: Value) -> Result<Value> {
    let german = access.german();
    swap(&mut doc, &mut |key| {
        let Some(id) = key.strip_prefix("include:") else {
            let mut block = app(key);
            block["attrs"]["label"] = json!(words(key, german));
            return Ok(vec![block]);
        };
        let found = id
            .parse()
            .map(|id: i64| access.page(Id::from(id), Role::View));
        let Ok(Ok(found)) = found else {
            return Ok(Vec::new());
        };
        Ok(vec![linked(&found.page.title, &format!("/pages/{id}"), "")])
    })?;
    Ok(doc)
}
