use acloud::serde_json::Value;

use crate::document::{children, link_of};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Form {
    Markdown,
    Html,
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '|') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn has(node: &Value, mark: &str) -> bool {
    let marks = node["marks"].as_array().into_iter().flatten();
    marks.into_iter().any(|found| found["type"] == mark)
}

pub fn is_web_address(href: &str) -> bool {
    ["https://", "http://", "mailto:", "/"]
        .iter()
        .any(|start| href.starts_with(start))
}

fn styled(node: &Value, form: Form) -> String {
    let raw = node["text"].as_str().unwrap_or_default();
    let mut text = match form {
        Form::Markdown => plain(raw),
        Form::Html => escape(raw),
    };
    let pairs = match form {
        Form::Markdown => [
            ("bold", "**", "**"),
            ("italic", "*", "*"),
            ("strike", "~~", "~~"),
            ("underline", "", ""),
        ],
        Form::Html => [
            ("bold", "<strong>", "</strong>"),
            ("italic", "<em>", "</em>"),
            ("strike", "<s>", "</s>"),
            ("underline", "<u>", "</u>"),
        ],
    };
    for (mark, before, after) in pairs {
        if has(node, mark) && !text.trim().is_empty() {
            text = format!("{before}{text}{after}");
        }
    }
    match link_of(node).filter(|href| is_web_address(href)) {
        Some(href) if form == Form::Markdown => format!("[{text}](<{}>)", href.replace('>', "%3E")),
        Some(href) => format!("<a href=\"{}\">{text}</a>", escape(href)),
        None => text,
    }
}

pub fn inline(node: &Value, form: Form) -> String {
    let word = |name: &str| {
        let text = node["attrs"][name].as_str().unwrap_or_default();
        match form {
            Form::Markdown => plain(text),
            Form::Html => escape(text),
        }
    };
    match node["type"].as_str().unwrap_or_default() {
        "text" => styled(node, form),
        "mention" => word("label"),
        "due" => word("date"),
        "status" if form == Form::Markdown => format!("`{}`", word("text")),
        "status" => format!("<code>{}</code>", word("text")),
        "hardBreak" if form == Form::Markdown => "  \n".to_owned(),
        "hardBreak" => "<br>".to_owned(),
        "image" => {
            let source = node["attrs"]["src"].as_str().unwrap_or_default();
            let name = word("alt");
            match form {
                Form::Markdown => format!("*[{name}]*"),
                Form::Html if source.starts_with("data:image/") => {
                    format!("<img src=\"{}\" alt=\"{name}\">", escape(source))
                }
                Form::Html => format!("<em>[{name}]</em>"),
            }
        }
        _ => children(node)
            .iter()
            .map(|child| inline(child, form))
            .collect(),
    }
}

pub fn inside(node: &Value, form: Form) -> String {
    children(node)
        .iter()
        .map(|child| inline(child, form))
        .collect()
}

pub fn code_of(node: &Value) -> String {
    children(node)
        .iter()
        .filter_map(|part| part["text"].as_str())
        .collect()
}
