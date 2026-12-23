use acloud::Result;
use acloud::serde_json::Value;

use crate::fail;

const MAX_RICH_BYTES: usize = 200_000;
const MAX_RICH_DEPTH: usize = 16;

fn broken() -> acloud::Error {
    fail::invalid(
        "This text cannot be read as a document.",
        "Dieser Text kann nicht als Dokument gelesen werden.",
    )
}

fn collect(node: &Value, depth: usize, out: &mut String) -> Result<()> {
    if depth > MAX_RICH_DEPTH {
        return Err(broken());
    }
    let Some(object) = node.as_object() else {
        return Err(broken());
    };
    if !object.get("type").is_some_and(Value::is_string) {
        return Err(broken());
    }
    if let Some(text) = object.get("text").and_then(Value::as_str) {
        out.push_str(text);
    }
    if let Some(children) = object.get("content") {
        let list = children.as_array().ok_or_else(broken)?;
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
        return Err(fail::invalid(
            "This text is too large.",
            "Dieser Text ist zu groß.",
        ));
    }
    let mut text = String::new();
    collect(document, 0, &mut text)?;
    Ok(text.trim().to_owned())
}

pub fn simplified(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase()
}

pub fn first_word(name: &str) -> &str {
    let next = name.char_indices().skip(1).find(|(_, c)| c.is_uppercase());
    next.map_or(name, |(at, _)| &name[..at])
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
