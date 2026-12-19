use serde_json::Value;

use super::{MAX_RICH_BYTES, MAX_RICH_DEPTH};
use crate::{Error, Result};

fn collect(node: &Value, depth: usize, out: &mut String) -> Result<()> {
    if depth > MAX_RICH_DEPTH {
        return Err(Error::invalid("body", "too deeply nested"));
    }
    let Some(object) = node.as_object() else {
        return Err(Error::invalid("body", "not a document node"));
    };
    if !object.get("type").is_some_and(Value::is_string) {
        return Err(Error::invalid("body", "a node needs a type"));
    }
    if let Some(text) = object.get("text").and_then(Value::as_str) {
        out.push_str(text);
    }
    if let Some(children) = object.get("content") {
        let list = children
            .as_array()
            .ok_or_else(|| Error::invalid("body", "content must be a list"))?;
        for child in list {
            collect(child, depth + 1, out)?;
        }
        if matches!(
            object.get("type").and_then(Value::as_str),
            Some("paragraph" | "heading" | "list_item" | "listItem")
        ) {
            out.push('\n');
        }
    }
    Ok(())
}

pub fn plain_text(document: &Value) -> Result<String> {
    if document.to_string().len() > MAX_RICH_BYTES {
        return Err(Error::invalid("body", "too large"));
    }
    let mut text = String::new();
    collect(document, 0, &mut text)?;
    Ok(text.trim().to_owned())
}

pub fn mentions(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    for word in text.split_whitespace() {
        if let Some(name) = word.strip_prefix('@') {
            let name: String = name
                .chars()
                .take_while(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-'))
                .collect();
            let name = name.trim_end_matches('.').to_owned();
            if !name.is_empty() && !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}
