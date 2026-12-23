mod links;
mod quote;
mod read;
mod write;

#[cfg(test)]
mod tests;

pub use quote::{forwarded, quoted};
pub use read::{from_text, lead, split};
pub use write::{html, text};

use acloud::serde_json::{Value, json};

pub fn empty() -> Value {
    json!({"type": "doc", "content": [{"type": "paragraph"}]})
}

fn list<'a>(node: &'a Value, name: &str) -> &'a [Value] {
    node.get(name)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

fn kind(node: &Value) -> &str {
    node.get("type").and_then(Value::as_str).unwrap_or_default()
}

fn attribute<'a>(node: &'a Value, name: &str) -> Option<&'a Value> {
    node.get("attrs")
        .and_then(|attributes| attributes.get(name))
}

fn word<'a>(node: &'a Value, name: &str) -> &'a str {
    attribute(node, name)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

fn number(node: &Value, name: &str) -> i64 {
    attribute(node, name)
        .and_then(Value::as_i64)
        .unwrap_or_default()
}
