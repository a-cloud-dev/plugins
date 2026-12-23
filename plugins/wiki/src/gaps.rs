use std::collections::BTreeMap;

use acloud::serde_json::{Value, json};

const MOST_GAPS: usize = 12;
const MOST_NAME: usize = 40;
const MOST_VALUE: usize = 200;

pub type Values = BTreeMap<String, String>;

fn next(text: &str) -> Option<(&str, &str, &str)> {
    let (before, rest) = text.split_once("{{")?;
    let (name, after) = rest.split_once("}}")?;
    Some((before, name, after))
}

fn cleaned(name: &str) -> Option<&str> {
    let name = name.trim();
    let is_name =
        !name.is_empty() && name.chars().count() <= MOST_NAME && !name.contains(['{', '}']);
    is_name.then_some(name)
}

fn collect(text: &str, out: &mut Vec<String>) {
    let mut left = text;
    while let Some((_, name, after)) = next(left) {
        if let Some(name) = cleaned(name) {
            if out.len() < MOST_GAPS && !out.iter().any(|one| one == name) {
                out.push(name.to_owned());
            }
        }
        left = after;
    }
}

fn walk(node: &Value, out: &mut Vec<String>) {
    if node["type"] == "codeBlock" {
        return;
    }
    if let Some(text) = node["text"].as_str() {
        collect(text, out);
    }
    for child in crate::document::children(node) {
        walk(child, out);
    }
}

pub fn of(title: &str, doc: &Value) -> Vec<String> {
    let mut out = Vec::new();
    collect(title, &mut out);
    walk(doc, &mut out);
    out
}

pub fn filled(text: &str, values: &Values) -> String {
    let mut out = String::new();
    let mut left = text;
    while let Some((before, name, after)) = next(left) {
        out.push_str(before);
        let value = cleaned(name).and_then(|name| values.get(name));
        let value: Option<String> =
            value.map(|value| value.trim().chars().take(MOST_VALUE).collect());
        match value.filter(|value| !value.is_empty()) {
            Some(value) => out.push_str(&value),
            None => out.push_str(&format!("{{{{{name}}}}}")),
        }
        left = after;
    }
    out.push_str(left);
    out
}

pub fn fill(node: &mut Value, values: &Values) {
    if node["type"] == "codeBlock" {
        return;
    }
    if let Some(text) = node["text"].as_str().filter(|text| text.contains("{{")) {
        node["text"] = json!(filled(text, values));
    }
    if let Some(content) = node.get_mut("content").and_then(Value::as_array_mut) {
        content.iter_mut().for_each(|child| fill(child, values));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gaps_are_found_once_and_code_is_left_alone() {
        let line = |kind: &str, text: &str| json!({"type": kind, "content": [{"type": "text", "text": text}]});
        let mut doc = json!({"type": "doc", "content": [
            line("paragraph", "For {{ Customer }} by {{Day}}, {{Customer}} and {{}}"),
            line("codeBlock", "{{ image.tag }}"),
        ]});
        assert_eq!(of("Visit {{Customer}}", &doc), ["Customer", "Day"]);
        let values = Values::from([("Customer".to_owned(), " {{Day}} Ltd ".to_owned())]);
        fill(&mut doc, &values);
        let text = &doc["content"][0]["content"][0]["text"];
        assert_eq!(text, "For {{Day}} Ltd by {{Day}}, {{Day}} Ltd and {{}}");
        assert_eq!(doc["content"][1]["content"][0]["text"], "{{ image.tag }}");
        assert_eq!(filled("a }} {{ b", &values), "a }} {{ b");
    }
}
