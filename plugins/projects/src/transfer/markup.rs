use acloud::serde_json::Value;

const MARKS: [(&str, &str); 4] = [
    ("code", "{{}}"),
    ("bold", "**"),
    ("italic", "__"),
    ("strike", "--"),
];
const DEEPEST: usize = 16;

fn marked(node: &Value) -> String {
    let text = node["text"].as_str().unwrap_or_default();
    let inner = text.trim();
    let Some(marks) = node["marks"].as_array().filter(|_| !inner.is_empty()) else {
        return text.to_owned();
    };
    let mut held = inner.to_owned();
    for (name, signs) in MARKS {
        if marks.iter().any(|mark| mark["type"] == name) {
            let (before, after) = signs.split_at(signs.len() / 2);
            held = format!("{before}{held}{after}");
        }
    }
    let address = marks
        .iter()
        .find_map(|mark| mark["attrs"]["href"].as_str())
        .filter(|address| !address.contains([']', '|']));
    if let Some(address) = address {
        held = match inner == address {
            true => format!("[{address}]"),
            false => format!("[{}|{address}]", held.replace(['|', ']'], " ")),
        };
    }
    let start = &text[..text.len() - text.trim_start().len()];
    let end = &text[text.trim_end().len()..];
    format!("{start}{held}{end}")
}

fn line(node: &Value, depth: usize) -> String {
    if node["type"] == "text" {
        return marked(node);
    }
    if node["type"] == "hardBreak" {
        return "\n".to_owned();
    }
    let children = node["content"].as_array().filter(|_| depth < DEEPEST);
    match children {
        Some(children) => children
            .iter()
            .map(|child| line(child, depth + 1))
            .collect(),
        None => String::new(),
    }
}

fn listed(attrs: &Value) -> String {
    let list = &attrs["list"];
    if list.is_null() {
        return String::new();
    }
    let level = list["level"].as_u64().unwrap_or(0).min(8) as usize;
    let sign = match list["kind"].as_str() {
        Some("ordered") => "#",
        _ => "*",
    };
    let state = match list["text"].as_str() {
        Some("☐") => "[ ] ",
        Some("☑") => "[x] ",
        _ => "",
    };
    format!("{} {state}", sign.repeat(level + 1))
}

fn blocks(node: &Value, depth: usize, out: &mut Vec<String>) {
    let attrs = &node["attrs"];
    match node["type"].as_str().unwrap_or_default() {
        "heading" => {
            let level = attrs["level"].as_u64().unwrap_or(1).clamp(1, 6);
            out.push(format!("h{level}. {}", line(node, 0)));
        }
        "codeBlock" => {
            let name = attrs["language"].as_str().unwrap_or_default();
            let sign = if name.is_empty() { "" } else { ":" };
            out.push(format!("{{code{sign}{name}}}\n{}\n{{code}}", line(node, 0)));
        }
        "paragraph" => out.push(format!("{}{}", listed(attrs), line(node, 0))),
        "tableRow" => {
            let cells = node["content"].as_array().into_iter().flatten();
            let cells: Vec<String> = cells.map(|cell| line(cell, 0)).collect();
            out.push(format!("|{}|", cells.join("|")));
        }
        _ if depth < DEEPEST => {
            for child in node["content"].as_array().into_iter().flatten() {
                blocks(child, depth + 1, out);
            }
        }
        _ => {}
    }
}

pub fn of(document: &Value) -> String {
    let mut out = Vec::new();
    blocks(document, 0, &mut out);
    out.join("\n").trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::super::{markdown, wiki};
    use super::of;

    #[test]
    fn a_text_comes_back_as_it_was_written() {
        let text = "## Steps\n1. Open **the** map\n  1. Zoom *in*\n- pier ~~old~~\n- [x] Rope\nSee [the plan](https://example.org/p) or [https://example.org](https://example.org)\n```java\nint a = b*c*d;\n```\nSnake_case 2-3-4";
        let document = markdown::document(text).unwrap();
        let written = of(&document);
        assert!(written.starts_with("h2. Steps\n# Open *the* map\n## Zoom _in_\n* pier -old-"));
        assert!(written.contains("[the plan|https://example.org/p]"));
        let again = markdown::document(&wiki::as_markdown(&written)).unwrap();
        assert_eq!(again, document);
    }
}
