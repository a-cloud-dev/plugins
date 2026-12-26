use std::collections::BTreeMap;

use acloud::blobs;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::document::UPLOAD;
use crate::tables::Attachment;
use crate::{attachments, pixels};

const MOST_BYTES: i64 = 8 * 1024 * 1024;

pub struct Budget(i64);

impl Default for Budget {
    fn default() -> Self {
        Self(MOST_BYTES)
    }
}

fn address(held: &[Attachment], blob: &str, budget: &mut Budget) -> Result<Option<String>> {
    let found = held
        .iter()
        .find(|one| one.blob == blob && attachments::is_picture(&one.media_type));
    let Some(picture) = found.filter(|one| one.size <= budget.0) else {
        return Ok(None);
    };
    budget.0 -= picture.size;
    let bytes = blobs::get(&picture.blob)?.bytes()?;
    let text = STANDARD.encode(bytes);
    Ok(Some(format!("data:{};base64,{text}", picture.media_type)))
}

fn walk(node: &mut Value, held: &[Attachment], budget: &mut Budget) -> Result<()> {
    if node["type"] == "image" {
        let source = node["attrs"]["src"].as_str().unwrap_or_default();
        let blob = source.strip_prefix(UPLOAD).unwrap_or_default().to_owned();
        if let Some(address) = address(held, &blob, budget)? {
            node["attrs"]["src"] = json!(address);
        }
    }
    if let Some(children) = node.get_mut("content").and_then(Value::as_array_mut) {
        for child in children {
            walk(child, held, budget)?;
        }
    }
    Ok(())
}

fn follow(node: &mut Value, newer: &BTreeMap<String, &Attachment>) {
    if node["type"] == "image" {
        let source = node["attrs"]["src"].as_str().unwrap_or_default();
        let blob = source.strip_prefix(UPLOAD).unwrap_or_default();
        if let Some(now) = newer.get(blob) {
            let told = node["attrs"]["width"].as_f64();
            node["attrs"]["src"] = json!(format!("{UPLOAD}{}", now.blob));
            let size = blobs::get(&now.blob).ok().as_ref().and_then(pixels::of);
            if let (Some(told), Some((width, height))) = (told, size) {
                let height = told * f64::from(height) / f64::from(width.max(1));
                node["attrs"]["height"] = json!(height.round());
            }
        }
    }
    if let Some(children) = node.get_mut("content").and_then(Value::as_array_mut) {
        children.iter_mut().for_each(|child| follow(child, newer));
    }
}

pub fn newest(held: &[Attachment], mut doc: Value) -> Value {
    let now: BTreeMap<Id, &Attachment> = held.iter().map(|one| (one.id, one)).collect();
    let newer: BTreeMap<String, &Attachment> = held
        .iter()
        .filter_map(|one| Some((one.blob.clone(), *now.get(&one.newest?)?)))
        .filter(|(_, one)| attachments::is_picture(&one.media_type))
        .collect();
    if !newer.is_empty() {
        follow(&mut doc, &newer);
    }
    doc
}

pub fn drawn(held: &[Attachment], mut doc: Value, budget: &mut Budget) -> Result<Value> {
    if doc.is_object() {
        doc = newest(held, doc);
        walk(&mut doc, held, budget)?;
    }
    Ok(doc)
}

pub fn pictures(page: Id, doc: Value, budget: &mut Budget) -> Result<Value> {
    drawn(&attachments::of(page)?, doc, budget)
}
