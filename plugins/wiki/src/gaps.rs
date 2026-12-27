use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::serde_json::{Value, json};

const MOST_GAPS: usize = 12;
const MOST_NAME: usize = 40;
const MOST_CHOICES: usize = 20;
const MOST_TOLD: usize = 400;
const MOST_VALUE: usize = 200;

pub type Values = BTreeMap<String, String>;

#[data]
#[derive(Debug, PartialEq, Eq)]
pub struct Gap {
    pub name: String,
    pub choices: Vec<String>,
}

fn next(text: &str) -> Option<(&str, &str, &str)> {
    let (before, rest) = text.split_once("{{")?;
    let (name, after) = rest.split_once("}}")?;
    Some((before, name, after))
}

fn gap(told: &str) -> Option<Gap> {
    if told.chars().count() > MOST_TOLD || told.contains(['{', '}']) {
        return None;
    }
    let (name, choices) = match told.split_once(':') {
        Some((name, choices)) if choices.contains('|') => (name, choices),
        _ => (told, ""),
    };
    let choices = choices.split('|').map(str::trim);
    let choices = choices.filter(|choice| !choice.is_empty());
    let name = name.trim();
    let is_name = !name.is_empty() && name.chars().count() <= MOST_NAME;
    is_name.then(|| Gap {
        name: name.to_owned(),
        choices: choices.take(MOST_CHOICES).map(str::to_owned).collect(),
    })
}

fn collect(text: &str, out: &mut Vec<Gap>) {
    let mut left = text;
    while let Some((_, name, after)) = next(left) {
        if let Some(found) = gap(name) {
            let has_room = out.len() < MOST_GAPS;
            match out.iter_mut().find(|one| one.name == found.name) {
                Some(known) if known.choices.is_empty() => known.choices = found.choices,
                None if has_room => out.push(found),
                _ => {}
            }
        }
        left = after;
    }
}

fn walk(node: &Value, out: &mut Vec<Gap>) {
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

pub fn of(title: &str, doc: &Value) -> Vec<Gap> {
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
        let value = gap(name).and_then(|gap| values.get(&gap.name));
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
        let named =
            |found: Vec<Gap>| -> Vec<String> { found.into_iter().map(|gap| gap.name).collect() };
        assert_eq!(named(of("Visit {{Customer}}", &doc)), ["Customer", "Day"]);
        let values = Values::from([("Customer".to_owned(), " {{Day}} Ltd ".to_owned())]);
        fill(&mut doc, &values);
        let text = &doc["content"][0]["content"][0]["text"];
        assert_eq!(text, "For {{Day}} Ltd by {{Day}}, {{Day}} Ltd and {{}}");
        assert_eq!(doc["content"][1]["content"][0]["text"], "{{ image.tag }}");
        assert_eq!(filled("a }} {{ b", &values), "a }} {{ b");
    }

    #[test]
    fn a_gap_can_offer_choices() {
        let doc = json!({"content": [{"type": "paragraph", "content": [{"type": "text", "text": "At {{Hour: 10:00}}, {{Size: small | large}}"}]}]});
        let found = of("{{Size}} boat", &doc);
        let gap = |name: &str, choices: &[&str]| Gap {
            name: name.to_owned(),
            choices: choices.iter().map(|one| (*one).to_owned()).collect(),
        };
        assert_eq!(
            found,
            [gap("Size", &["small", "large"]), gap("Hour: 10:00", &[])]
        );
        let values = Values::from([("Size".to_owned(), "large".to_owned())]);
        assert_eq!(
            filled("{{Size}} or {{Size: small | large}}", &values),
            "large or large"
        );
    }
}
