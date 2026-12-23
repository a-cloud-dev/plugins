use acloud::serde_json::Value;

use super::links::is_safe;
use super::quote::escape;
use super::{kind, list, number, word};

const INDENT: i64 = 24;

fn colour(value: &str) -> Option<&str> {
    let safe = |c: char| c.is_ascii_alphanumeric() || "#(),.% ".contains(c);
    (!value.is_empty() && value.len() < 40 && value.chars().all(safe)).then_some(value)
}

fn font(value: &str) -> Option<&str> {
    let safe = |c: char| c.is_ascii_alphanumeric() || " ,-".contains(c);
    (!value.is_empty() && value.len() < 100 && value.chars().all(safe)).then_some(value)
}

fn style(mark: &Value) -> String {
    let mut out = String::new();
    if let Some(found) = colour(word(mark, "color")) {
        out.push_str(&format!("color:{found};"));
    }
    if let Some(found) = font(word(mark, "fontFamily")) {
        out.push_str(&format!("font-family:{found};"));
    }
    let size = word(mark, "fontSize");
    if let Some(found) = colour(size) {
        out.push_str(&format!("font-size:{found};"));
    }
    out
}

fn wrapped(inner: String, mark: &Value) -> String {
    let tag = match kind(mark) {
        "bold" => "b",
        "italic" => "i",
        "underline" => "u",
        "strike" => "s",
        "superscript" => "sup",
        "subscript" => "sub",
        "code" => "code",
        "link" => {
            let to = word(mark, "href");
            return match is_safe(to) {
                true => format!("<a href=\"{}\">{inner}</a>", escape(to)),
                false => inner,
            };
        }
        "textStyle" => return format!("<span style=\"{}\">{inner}</span>", style(mark)),
        "highlight" => {
            let shade = colour(word(mark, "color")).unwrap_or("#fff3a3");
            return format!("<span style=\"background-color:{shade}\">{inner}</span>");
        }
        _ => return inner,
    };
    format!("<{tag}>{inner}</{tag}>")
}

fn inline_html(nodes: &[Value]) -> String {
    let mut out = String::new();
    for node in nodes {
        match kind(node) {
            "text" => {
                let words = node.get("text").and_then(Value::as_str).unwrap_or_default();
                let marks = list(node, "marks").iter();
                out.push_str(&marks.fold(escape(words), wrapped));
            }
            "hardBreak" => out.push_str("<br>"),
            "mention" => out.push_str(&escape(word(node, "label"))),
            _ => out.push_str(&inline_html(list(node, "content"))),
        }
    }
    out
}

struct Item<'a> {
    level: i64,
    ordered: bool,
    node: &'a Value,
}

fn item(node: &Value) -> Option<Item<'_>> {
    let list = super::attribute(node, "list").filter(|list| !list.is_null())?;
    let ordered = list.get("kind").and_then(Value::as_str) == Some("ordered");
    let level = list.get("level").and_then(Value::as_i64).unwrap_or(0);
    Some(Item {
        level: level.clamp(0, 8),
        ordered,
        node,
    })
}

fn tag(ordered: bool) -> &'static str {
    if ordered { "ol" } else { "ul" }
}

fn list_html(items: &[Item<'_>]) -> String {
    let mut out = String::new();
    let mut open: Vec<bool> = Vec::new();
    for item in items {
        let depth = usize::try_from(item.level).unwrap_or(0) + 1;
        while open.len() > depth || (open.len() == depth && open.last() != Some(&item.ordered)) {
            out.push_str(&format!("</{}>", tag(open.pop().unwrap_or(false))));
        }
        while open.len() < depth {
            open.push(item.ordered);
            out.push_str(&format!("<{}>", tag(item.ordered)));
        }
        let inner = inline_html(list(item.node, "content"));
        out.push_str(&format!("<li>{inner}</li>"));
    }
    while let Some(ordered) = open.pop() {
        out.push_str(&format!("</{}>", tag(ordered)));
    }
    out
}

fn paragraph_html(node: &Value) -> String {
    let mut style = String::from("margin:0 0 10px;");
    let align = word(node, "align");
    if ["center", "right", "justify"].contains(&align) {
        style.push_str(&format!("text-align:{align};"));
    }
    let indent = number(node, "indent").clamp(0, 10);
    if indent > 0 {
        style.push_str(&format!("margin-left:{}px;", indent * INDENT));
    }
    let inner = inline_html(list(node, "content"));
    let inner = if inner.is_empty() {
        "<br>".to_owned()
    } else {
        inner
    };
    format!("<p style=\"{style}\">{inner}</p>")
}

fn cell_html(node: &Value) -> String {
    let inner = blocks_html(list(node, "content"));
    let mut spans = String::new();
    for name in ["colspan", "rowspan"] {
        let span = number(node, name);
        if span > 1 {
            spans.push_str(&format!(" {name}=\"{span}\""));
        }
    }
    format!(
        "<td{spans} style=\"border:1px solid #c4c7c5;padding:6px;vertical-align:top\">{inner}</td>"
    )
}

fn table_html(node: &Value) -> String {
    let rows = list(node, "content").iter().map(|row| {
        let cells: String = list(row, "content").iter().map(cell_html).collect();
        format!("<tr>{cells}</tr>")
    });
    let rows: String = rows.collect();
    format!("<table style=\"border-collapse:collapse;margin:0 0 10px\">{rows}</table>")
}

fn block_html(node: &Value) -> String {
    let inside = || blocks_html(list(node, "content"));
    match kind(node) {
        "paragraph" => paragraph_html(node),
        "heading" => {
            let level = number(node, "level").clamp(1, 6);
            let inner = inline_html(list(node, "content"));
            format!("<h{level} style=\"margin:0 0 10px\">{inner}</h{level}>")
        }
        "table" => table_html(node),
        "codeBlock" => format!("<pre>{}</pre>", inline_html(list(node, "content"))),
        "blockquote" => format!(
            "<blockquote style=\"margin:0 0 10px 12px;border-left:2px solid #c4c7c5;padding-left:12px\">{}</blockquote>",
            inside()
        ),
        "horizontalRule" => "<hr>".to_owned(),
        _ => inside(),
    }
}

fn blocks_html(nodes: &[Value]) -> String {
    let mut out = String::new();
    let mut items: Vec<Item<'_>> = Vec::new();
    for node in nodes {
        if let Some(found) = item(node) {
            items.push(found);
            continue;
        }
        if !items.is_empty() {
            out.push_str(&list_html(&items));
            items.clear();
        }
        out.push_str(&block_html(node));
    }
    out.push_str(&list_html(&items));
    out
}

pub fn html(doc: &Value) -> String {
    blocks_html(list(doc, "content"))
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
