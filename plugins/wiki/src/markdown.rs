use acloud::serde_json::Value;

use crate::blocks::address;
use crate::document::children;
use crate::markup::{Form, code_of, inline, inside};

pub fn write(doc: &Value) -> String {
    let mut out = String::new();
    blocks(children(doc), &mut out);
    format!("{}\n", out.trim())
}

fn blocks(nodes: &[Value], out: &mut String) {
    let mut was_list = false;
    for node in nodes {
        let is_list = node["attrs"]["list"].is_object();
        if was_list && !is_list {
            out.push('\n');
        }
        was_list = is_list;
        block(node, out);
    }
    if was_list {
        out.push('\n');
    }
}

fn paragraph(node: &Value, out: &mut String) {
    let text = inside(node, Form::Markdown);
    let list = &node["attrs"]["list"];
    if !list.is_object() {
        if !text.trim().is_empty() {
            out.push_str(&format!("{text}\n\n"));
        }
        return;
    }
    let level = list["level"].as_u64().unwrap_or(0).min(8) as usize;
    let mark = match (list["kind"].as_str(), list["text"].as_str()) {
        (Some("ordered"), _) => "1.",
        (_, Some("☐")) => "- [ ]",
        (_, Some("☑" | "☒")) => "- [x]",
        _ => "-",
    };
    out.push_str(&format!("{}{mark} {text}\n", "    ".repeat(level)));
}

fn quoted(node: &Value, first: &str, out: &mut String) {
    let mut inner = String::new();
    blocks(children(node), &mut inner);
    out.push_str(&format!("> {first}\n"));
    for line in inner.trim().lines() {
        out.push_str(&format!("> {line}\n"));
    }
    out.push('\n');
}

fn block(node: &Value, out: &mut String) {
    match node["type"].as_str().unwrap_or_default() {
        "heading" => {
            let level = node["attrs"]["level"].as_u64().unwrap_or(1).clamp(1, 6) as usize;
            let text = inside(node, Form::Markdown);
            out.push_str(&format!("{} {text}\n\n", "#".repeat(level)));
        }
        "codeBlock" => {
            let language = node["attrs"]["language"].as_str().unwrap_or_default();
            let code = code_of(node);
            let fence = if code.contains("```") { "~~~~" } else { "```" };
            out.push_str(&format!("{fence}{language}\n{code}\n{fence}\n\n"));
        }
        "panel" => {
            let kind = match node["attrs"]["kind"].as_str() {
                Some("warning") => "[!WARNING]",
                Some("success") => "[!TIP]",
                Some("note") => "[!IMPORTANT]",
                _ => "[!NOTE]",
            };
            quoted(node, kind, out);
        }
        "expand" => blocks(children(node), out),
        "expandTitle" => {
            out.push_str(&format!("**{}**\n\n", inside(node, Form::Markdown)));
        }
        "table" => table(node, out),
        "pageBreak" => out.push_str("---\n\n"),
        "toc" => {}
        "appBlock" => {
            let key = node["attrs"]["key"].as_str().unwrap_or_default();
            let label = node["attrs"]["label"].as_str().unwrap_or(key);
            out.push_str(&format!("[{label}](<{}>)\n\n", address(key)));
        }
        "image" => out.push_str(&format!("{}\n\n", inline(node, Form::Markdown))),
        _ => paragraph(node, out),
    }
}

fn table(node: &Value, out: &mut String) {
    for (at, row) in children(node).iter().enumerate() {
        let cells: Vec<String> = children(row)
            .iter()
            .map(|cell| {
                let parts: Vec<String> = children(cell)
                    .iter()
                    .map(|part| inside(part, Form::Markdown).replace('\n', " "))
                    .collect();
                parts.join("<br>")
            })
            .collect();
        out.push_str(&format!("| {} |\n", cells.join(" | ")));
        if at == 0 {
            out.push_str(&format!("|{}\n", " --- |".repeat(cells.len().max(1))));
        }
    }
    out.push('\n');
}
