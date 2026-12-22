use acloud::serde_json::Value;

use crate::document::children;
use crate::markup::{Form, code_of, escape, inline, inside};

const STYLE: &str = "body{font:16px/1.6 system-ui,sans-serif;max-width:46rem;margin:3rem auto;padding:0 1rem;color:#1f2328}\
table{border-collapse:collapse}td,th{border:1px solid #d0d7de;padding:.4rem .7rem;text-align:left}\
pre{background:#f6f8fa;padding:1rem;overflow:auto}aside{border-left:4px solid #1a73e8;padding:.2rem 1rem;margin:1rem 0;background:#f6f8fa}\
img{max-width:100%;height:auto}section{break-before:page}.item{margin:.2rem 0}";

pub fn page(title: &str, language: &str, body: &str) -> String {
    format!(
        "<!doctype html><html lang=\"{language}\"><head><meta charset=\"utf-8\"><title>{}</title><style>{STYLE}</style></head><body>{body}</body></html>",
        escape(title)
    )
}

pub fn write(doc: &Value) -> String {
    blocks(doc)
}

fn blocks(node: &Value) -> String {
    let mut counts = [0u32; 9];
    children(node)
        .iter()
        .map(|child| match child["type"].as_str() {
            Some("paragraph") => paragraph(child, &mut counts),
            _ => {
                counts = [0; 9];
                block(child)
            }
        })
        .collect()
}

fn paragraph(node: &Value, counts: &mut [u32; 9]) -> String {
    let text = inside(node, Form::Html);
    let list = &node["attrs"]["list"];
    if !list.is_object() {
        *counts = [0; 9];
        return format!("<p>{text}</p>");
    }
    let level = usize::try_from(list["level"].as_u64().unwrap_or(0).min(8)).unwrap_or(0);
    counts[level + 1..].fill(0);
    let mark = if list["kind"] == "ordered" {
        counts[level] += 1;
        format!("{}.", counts[level])
    } else {
        counts[level] = 0;
        escape(list["text"].as_str().unwrap_or("•"))
    };
    let indent = (level + 1) * 24;
    format!("<div class=\"item\" style=\"margin-left:{indent}px\">{mark} {text}</div>")
}

fn table(node: &Value) -> String {
    let mut out = "<table>".to_owned();
    for row in children(node) {
        let tag = if row["attrs"]["header"] == true {
            "th"
        } else {
            "td"
        };
        out.push_str("<tr>");
        for cell in children(row) {
            out.push_str(&format!("<{tag}>{}</{tag}>", blocks(cell)));
        }
        out.push_str("</tr>");
    }
    out + "</table>"
}

fn block(node: &Value) -> String {
    match node["type"].as_str().unwrap_or_default() {
        "heading" => {
            let level = node["attrs"]["level"].as_u64().unwrap_or(1).clamp(1, 5) + 1;
            format!("<h{level}>{}</h{level}>", inside(node, Form::Html))
        }
        "codeBlock" => format!("<pre><code>{}</code></pre>", escape(&code_of(node))),
        "panel" => format!("<aside>{}</aside>", blocks(node)),
        "expand" => blocks(node),
        "expandTitle" => format!("<p><strong>{}</strong></p>", inside(node, Form::Html)),
        "table" => table(node),
        "pageBreak" => "<hr>".to_owned(),
        "toc" => String::new(),
        "image" => format!("<p>{}</p>", inline(node, Form::Html)),
        _ => paragraph(node, &mut [0; 9]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use acloud::serde_json::json;

    #[test]
    fn numbered_lists_count_and_start_again() {
        let item = |level: u8, kind: &str| json!({"type": "paragraph", "attrs": {"list": {"level": level, "kind": kind, "text": "•"}}, "content": [{"type": "text", "text": "x"}]});
        let plain = json!({"type": "paragraph", "content": [{"type": "text", "text": "y"}]});
        let doc = json!({"type": "doc", "content": [item(0, "ordered"), item(1, "ordered"), item(0, "ordered"), item(1, "bullet"), plain, item(0, "ordered")]});
        let shown = write(&doc);
        let marks: Vec<&str> = shown
            .split("px\">")
            .skip(1)
            .filter_map(|part| part.split(' ').next())
            .collect();
        assert_eq!(marks, ["1.", "1.", "2.", "•", "1."]);
    }
}
