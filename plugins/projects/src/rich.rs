use std::collections::HashSet;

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

#[derive(Default)]
struct Reading {
    text: String,
    typed: String,
    picked: Vec<String>,
}

impl Reading {
    fn of(document: &Value) -> Result<Self> {
        let mut reading = Self::default();
        reading.collect(document, 0)?;
        Ok(reading)
    }

    fn say(&mut self, text: &str) {
        self.text.push_str(text);
        self.typed.push_str(text);
    }

    fn name(&mut self, node: &Value) {
        let label = node["attrs"]["label"].as_str().unwrap_or_default();
        let name = label.trim_start_matches('@').trim();
        if name.is_empty() {
            return;
        }
        self.text.push('@');
        self.text.push_str(name);
        self.typed.push(' ');
        self.picked.push(name.to_owned());
    }

    fn collect(&mut self, node: &Value, depth: usize) -> Result<()> {
        if depth > MAX_RICH_DEPTH {
            return Err(broken());
        }
        let kind = node
            .get("type")
            .and_then(Value::as_str)
            .ok_or_else(broken)?;
        if kind == "mention" {
            self.name(node);
        }
        if let Some(text) = node.get("text").and_then(Value::as_str) {
            self.say(text);
        }
        if let Some(children) = node.get("content") {
            for child in children.as_array().ok_or_else(broken)? {
                self.collect(child, depth + 1)?;
            }
            if matches!(kind, "paragraph" | "heading" | "list_item" | "listItem") {
                self.say("\n");
            }
        }
        Ok(())
    }
}

pub fn plain_text(document: &Value) -> Result<String> {
    if document.to_string().len() > MAX_RICH_BYTES {
        return Err(fail::invalid(
            "This text is too large.",
            "Dieser Text ist zu groß.",
        ));
    }
    Ok(Reading::of(document)?.text.trim().to_owned())
}

pub fn named(document: &Value) -> Result<Vec<String>> {
    let reading = Reading::of(document)?;
    let mut names = reading.picked;
    names.extend(mentions(&reading.typed));
    let mut met = HashSet::new();
    names.retain(|name| met.insert(simplified(name)));
    Ok(names)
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
