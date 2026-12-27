use acloud::serde_json::{Map, Value};

use crate::document::children;

const MOST_NODES: usize = 20_000;
const MOST_CELLS: u64 = 5000;
const MOST_DEPTH: usize = 32;
const COLORS: [&str; 6] = ["grey", "blue", "green", "yellow", "red", "purple"];
const KINDS: [&str; 4] = ["info", "note", "warning", "success"];
const MARKS: [&str; 6] = [
    "bold",
    "italic",
    "underline",
    "strike",
    "superscript",
    "subscript",
];

fn is_id(text: &str) -> bool {
    text.len() <= 80
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_:.-".contains(c))
}

fn is_language(text: &str) -> bool {
    text.len() <= 40
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_+#. -".contains(c))
}

pub fn is_day(text: &str) -> bool {
    let shape: Vec<u8> = text
        .bytes()
        .map(|b| if b.is_ascii_digit() { b'0' } else { b })
        .collect();
    shape == b"0000-00-00"
}

fn is_list(list: &Value) -> bool {
    let kind = list["kind"].as_str().unwrap_or_default();
    let level = list["level"].as_u64().is_some_and(|level| level <= 8);
    let mark = list["text"]
        .as_str()
        .is_some_and(|text| text.chars().count() <= 40);
    level && mark && matches!(kind, "bullet" | "ordered")
}

fn fits(kind: &str, name: &str, value: &Value) -> bool {
    let text = value.as_str().unwrap_or_default();
    let whole = |most: u64| value.as_u64().is_some_and(|n| (1..=most).contains(&n));
    match (kind, name) {
        ("paragraph" | "heading", "list") => is_list(value),
        ("paragraph" | "heading" | "table", "styleId") => is_id(text),
        ("heading", "level") => whole(6),
        ("tableRow", "header") => value.is_boolean(),
        ("tableCell", "colspan" | "rowspan") => whole(100),
        ("image", "width" | "height") => whole(10_000),
        ("panel", "kind") => KINDS.contains(&text),
        ("codeBlock", "language") => is_language(text),
        ("expand", "open") => value.is_boolean(),
        ("status", "color") => COLORS.contains(&text),
        ("status", "text") | ("mention", "label") | ("image", "alt") => value.is_string(),
        ("mention", "userId") => value.is_u64(),
        ("due", "date") => text.is_empty() || is_day(text),
        ("appBlock", "key") => crate::blocks::is_key(text),
        ("toc", "items") => value.is_array(),
        ("image", "src") => !text.is_empty() && !text.chars().any(char::is_control),
        _ => false,
    }
}

fn is_node(kind: &str) -> bool {
    matches!(
        kind,
        "doc"
            | "text"
            | "paragraph"
            | "heading"
            | "hardBreak"
            | "pageBreak"
            | "table"
            | "tableRow"
            | "tableCell"
            | "image"
            | "panel"
            | "expand"
            | "expandTitle"
            | "codeBlock"
            | "toc"
            | "appBlock"
            | "status"
            | "mention"
            | "due"
    )
}

fn is_mark(mark: &Value) -> bool {
    let kind = mark["type"].as_str().unwrap_or_default();
    match kind {
        "link" => mark["attrs"]["href"]
            .as_str()
            .is_some_and(|href| !href.is_empty() && !href.chars().any(char::is_control)),
        _ => MARKS.contains(&kind),
    }
}

fn is_known(name: &str) -> bool {
    matches!(name, "type" | "attrs" | "content" | "marks" | "text")
}

fn is_well_formed(node: &Map<String, Value>) -> bool {
    let kind = node.get("type").and_then(Value::as_str).unwrap_or_default();
    let is_text = node
        .get("text")
        .is_none_or(|text| kind == "text" && text.as_str().is_some_and(|text| !text.is_empty()));
    let attrs = node.get("attrs").is_none_or(|attrs| {
        let attrs = attrs.as_object();
        attrs.is_some_and(|attrs| attrs.iter().all(|(name, value)| fits(kind, name, value)))
    });
    let marks = node.get("marks").is_none_or(|marks| {
        let marks = marks.as_array();
        marks.is_some_and(|marks| marks.len() <= 9 && marks.iter().all(is_mark))
    });
    let content = node.get("content").is_none_or(Value::is_array);
    is_node(kind) && is_text && attrs && marks && content && node.keys().all(|name| is_known(name))
}

fn cells(table: &Value) -> u64 {
    let width = |row: &Value| {
        let spans = children(row)
            .iter()
            .map(|cell| cell["attrs"]["colspan"].as_u64().unwrap_or(1));
        spans.sum::<u64>()
    };
    let rows = children(table);
    let widest = rows.iter().map(width).max().unwrap_or(0);
    widest * rows.len() as u64
}

pub fn fault(doc: &Value) -> Option<String> {
    let mut open = vec![(doc, 1)];
    let mut nodes = 0;
    while let Some((node, depth)) = open.pop() {
        nodes += 1;
        if nodes > MOST_NODES || depth > MOST_DEPTH {
            return Some("too large".to_owned());
        }
        if !node.as_object().is_some_and(is_well_formed) {
            return Some(node.to_string().chars().take(200).collect());
        }
        if node["type"] == "table" && cells(node) > MOST_CELLS {
            return Some("a table is too large".to_owned());
        }
        open.extend(children(node).iter().map(|child| (child, depth + 1)));
    }
    None
}
