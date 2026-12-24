use acloud::serde_json::{Value, json};

use crate::document::{self, CHILDREN, link_of};

const PREFIX: &str = "/apps/wiki/blocks/";
const MOST_KEY: usize = 80;

pub fn document(blocks: Vec<Value>) -> Value {
    json!({"type": "doc", "content": blocks})
}

pub fn app(key: &str) -> Value {
    json!({"type": "appBlock", "attrs": {"key": key}})
}

pub fn child_pages() -> Value {
    app("children")
}

pub fn is_key(key: &str) -> bool {
    let fits = |b: u8| b.is_ascii_alphanumeric() || b"_:.-".contains(&b);
    (1..=MOST_KEY).contains(&key.len()) && key.bytes().all(fits)
}

pub fn address(key: &str) -> String {
    if key == "children" {
        CHILDREN.to_owned()
    } else {
        format!("{PREFIX}{key}")
    }
}

pub fn key_in(address: &str) -> Option<&str> {
    if address == CHILDREN {
        return Some("children");
    }
    address.strip_prefix(PREFIX).filter(|key| is_key(key))
}

pub fn page_in(key: &str) -> Option<i64> {
    let id = key.strip_prefix("include:");
    let id = id.or_else(|| key.strip_prefix("excerpt:"))?;
    id.parse().ok()
}

pub fn key_of(node: &Value) -> Option<&str> {
    if node["type"] == "appBlock" {
        return node["attrs"]["key"].as_str();
    }
    match (node["type"].as_str(), document::children(node)) {
        (Some("paragraph"), [only]) => link_of(only).and_then(key_in),
        _ => None,
    }
}

pub fn renew(node: &mut Value) {
    if node["type"] == "paragraph" {
        if let Some(key) = key_of(node) {
            *node = app(key);
        }
        return;
    }
    if let Some(inside) = node.get_mut("content").and_then(Value::as_array_mut) {
        inside.iter_mut().for_each(renew);
    }
}

pub fn renewed(mut doc: Value) -> Value {
    renew(&mut doc);
    doc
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

pub fn link(title: &str, address: &str) -> Value {
    json!({"type": "text", "text": title, "marks": [{"type": "link", "attrs": {"href": address}}]})
}
