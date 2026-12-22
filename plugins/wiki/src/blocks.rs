use acloud::serde_json::{Value, json};

use crate::document::CHILDREN;

pub fn document(blocks: Vec<Value>) -> Value {
    json!({"type": "doc", "content": blocks})
}

pub fn child_pages(label: &str) -> Value {
    json!({"type": "paragraph", "content": [
        {"type": "text", "text": label, "marks": [{"type": "link", "attrs": {"href": CHILDREN}}]}
    ]})
}

fn inline(value: &str) -> Vec<Value> {
    if value.is_empty() {
        Vec::new()
    } else {
        vec![json!({"type": "text", "text": value})]
    }
}

pub fn p(value: &str) -> Value {
    json!({"type": "paragraph", "content": inline(value)})
}

pub fn h(level: u8, value: &str) -> Value {
    json!({"type": "heading", "attrs": {"level": level, "styleId": format!("Heading{level}")}, "content": inline(value)})
}

pub fn item(mark: &str, kind: &str, value: &str) -> Value {
    let format = if kind == "ordered" {
        "decimal"
    } else {
        "bullet"
    };
    json!({"type": "paragraph", "attrs": {"list": {"numId": null, "level": 0, "kind": kind, "format": format, "text": mark}}, "content": inline(value)})
}

pub fn bullets(values: &[&str]) -> Vec<Value> {
    values.iter().map(|v| item("•", "bullet", v)).collect()
}

pub fn todos(values: &[&str]) -> Vec<Value> {
    values.iter().map(|v| item("☐", "bullet", v)).collect()
}

pub fn numbered(values: &[&str]) -> Vec<Value> {
    values.iter().map(|v| item("%1.", "ordered", v)).collect()
}

pub fn panel(kind: &str, value: &str) -> Value {
    json!({"type": "panel", "attrs": {"kind": kind}, "content": [p(value)]})
}

pub fn table(rows: &[&[&str]]) -> Value {
    let body: Vec<Value> = rows
        .iter()
        .enumerate()
        .map(|(index, row)| {
            let cells: Vec<Value> = row
                .iter()
                .map(|cell| json!({"type": "tableCell", "content": [p(cell)]}))
                .collect();
            json!({"type": "tableRow", "attrs": {"header": index == 0}, "content": cells})
        })
        .collect();
    json!({"type": "table", "content": body})
}

pub fn status(value: &str, color: &str) -> Value {
    json!({"type": "paragraph", "content": [{"type": "status", "attrs": {"text": value, "color": color}}]})
}
