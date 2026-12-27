use acloud::serde_json::Value;

use super::links::is_safe;
use super::{kind, list, word};

struct Item {
    level: i64,
    ordered: bool,
}

fn item(node: &Value) -> Option<Item> {
    let list = super::attribute(node, "list").filter(|list| !list.is_null())?;
    let ordered = list.get("kind").and_then(Value::as_str) == Some("ordered");
    let level = list.get("level").and_then(Value::as_i64).unwrap_or(0);
    Some(Item {
        level: level.clamp(0, 8),
        ordered,
    })
}

fn inline_text(nodes: &[Value], out: &mut String) {
    for node in nodes {
        match kind(node) {
            "text" => {
                let words = node.get("text").and_then(Value::as_str).unwrap_or_default();
                out.push_str(words);
                let links = list(node, "marks")
                    .iter()
                    .filter(|mark| kind(mark) == "link");
                for to in links.map(|mark| word(mark, "href")) {
                    let bare = to.trim_start_matches("mailto:").trim_end_matches('/');
                    if is_safe(to) && !words.contains(bare) && !bare.ends_with(words) {
                        out.push_str(&format!(" <{to}>"));
                    }
                }
            }
            "hardBreak" => out.push('\n'),
            "mention" => out.push_str(word(node, "label")),
            _ => inline_text(list(node, "content"), out),
        }
    }
}

fn row_text(row: &Value) -> String {
    let cells = list(row, "content").iter().map(|cell| {
        let mut out = String::new();
        blocks_text(list(cell, "content"), &mut out);
        out.trim().replace('\n', " ")
    });
    cells.collect::<Vec<_>>().join(" | ")
}

fn blocks_text(nodes: &[Value], out: &mut String) {
    let mut counts = [0_usize; 9];
    let mut was_item = false;
    for node in nodes {
        let found = item(node);
        if was_item && found.is_none() {
            out.push('\n');
            counts = [0; 9];
        }
        was_item = found.is_some();
        if let Some(found) = found {
            let level = usize::try_from(found.level).unwrap_or(0);
            counts[level] += 1;
            counts[level + 1..].fill(0);
            out.push_str(&"  ".repeat(level));
            match found.ordered {
                true => out.push_str(&format!("{}. ", counts[level])),
                false => out.push_str("- "),
            }
            inline_text(list(node, "content"), out);
            out.push('\n');
            continue;
        }
        match kind(node) {
            "paragraph" | "heading" | "codeBlock" => {
                inline_text(list(node, "content"), out);
                out.push_str("\n\n");
            }
            "table" => {
                for row in list(node, "content") {
                    out.push_str(&row_text(row));
                    out.push('\n');
                }
                out.push('\n');
            }
            _ => blocks_text(list(node, "content"), out),
        }
    }
}

pub fn text(doc: &Value) -> String {
    let mut out = String::new();
    blocks_text(list(doc, "content"), &mut out);
    out.trim_end().to_owned()
}
