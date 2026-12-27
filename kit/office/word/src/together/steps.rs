use std::collections::BTreeMap;
use std::sync::Arc;

use office_bridge::read;
use office_bridge::together::tree::{change, changed};
use serde_json::{Map, Value, json};
use wordcraft_engine::doc::{Blocks, Document, Part};

use super::flat::differing;

pub fn text(value: &impl serde::Serialize) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| error.to_string())
}

pub fn line(old: &Blocks, new: &Blocks) -> Result<Vec<Value>, String> {
    let mut steps = Vec::new();
    for cut in differing(old, new) {
        if cut.old.len() == cut.new.len() {
            for (at, after) in cut.old.clone().zip(&new[cut.new]) {
                let step = change(&text(&*old[at])?, &text(&**after)?);
                steps.extend(step.map(|step| json!([at, step])));
            }
        } else {
            let put: Result<Vec<Value>, String> =
                new[cut.new].iter().map(|block| text(&**block)).collect();
            steps.push(json!([cut.old.start, cut.old.len(), put?]));
        }
    }
    Ok(steps)
}

fn place(value: &Value) -> Result<usize, String> {
    let at = value.as_u64().ok_or("a place is missing")?;
    usize::try_from(at).map_err(|error| error.to_string())
}

pub fn change_line(blocks: &mut Blocks, steps: &Value) -> Result<(), String> {
    for step in steps.as_array().ok_or("the text is missing")?.iter().rev() {
        let at = place(&step[0])?;
        if let Some(put) = step[2].as_array() {
            let end = at + place(&step[1])?;
            if end > blocks.len() {
                return Err("the change lies outside".into());
            }
            let put: Result<Blocks, String> = put.iter().map(read).collect();
            blocks.splice(at..end, put?);
        } else {
            let held = blocks.get_mut(at).ok_or("the change lies outside")?;
            *held = Arc::new(read(&changed(&text(&**held)?, &step[1])?)?);
        }
    }
    Ok(())
}

pub fn parts(
    old: &BTreeMap<u32, Part>,
    new: &BTreeMap<u32, Part>,
) -> Result<Map<String, Value>, String> {
    let mut steps = Map::new();
    for id in old.keys().filter(|id| !new.contains_key(id)) {
        steps.insert(id.to_string(), Value::Null);
    }
    for (id, part) in new {
        let step = match old.get(id) {
            Some(before) if before.kind == part.kind => {
                let blocks = line(&before.blocks, &part.blocks)?;
                if blocks.is_empty() && before.body == part.body {
                    continue;
                }
                json!({ "blocks": blocks, "body": part.body })
            }
            _ => json!({ "whole": text(part)? }),
        };
        steps.insert(id.to_string(), step);
    }
    Ok(steps)
}

pub fn change_parts(parts: &mut BTreeMap<u32, Part>, steps: &Value) -> Result<(), String> {
    for (id, step) in steps.as_object().ok_or("the parts are missing")? {
        let id: u32 = id.parse().map_err(|_| "a part has no number")?;
        if step.is_null() {
            parts.remove(&id);
        } else if let Some(whole) = step.get("whole") {
            parts.insert(id, read(whole)?);
        } else {
            let part = parts.get_mut(&id).ok_or("a part is missing")?;
            change_line(&mut part.blocks, &step["blocks"])?;
            part.body = read(&step["body"])?;
        }
    }
    Ok(())
}

pub fn media(old: &Document, new: &Document) -> Result<Option<Value>, String> {
    let added: BTreeMap<_, _> = new
        .media
        .iter()
        .filter(|(name, _)| !old.media.contains_key(*name))
        .map(|(name, bytes)| (name.clone(), bytes.clone()))
        .collect();
    if added.is_empty() {
        return Ok(None);
    }
    let mut holder = Document::new();
    holder.media = added;
    Ok(Some(text(&holder)?["media"].take()))
}

pub fn add_media(document: &mut Document, added: &Value) -> Result<(), String> {
    if added.is_null() {
        return Ok(());
    }
    let mut holder = text(&Document::new())?;
    holder["media"] = added.clone();
    document.media.extend(read::<Document>(&holder)?.media);
    Ok(())
}
