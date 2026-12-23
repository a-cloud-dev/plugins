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
