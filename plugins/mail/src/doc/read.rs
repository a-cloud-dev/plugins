use acloud::serde_json::{Value, json};

use super::links::{Piece, pieces};

const MAX_LINES: usize = 1500;
const MAX_CHARS: usize = 60_000;
const SEPARATORS: [&str; 6] = [
    "-----original message-----",
    "-----ursprüngliche nachricht-----",
    "---------- forwarded message",
    "---------- weitergeleitete nachricht",
    "________________________________",
    "begin forwarded message:",
];

fn inline(line: &str) -> Vec<Value> {
    let nodes = pieces(line).into_iter().map(|piece| match piece {
        Piece::Words(words) => json!({"type": "text", "text": words}),
        Piece::Link { shown, to } => json!({
            "type": "text",
            "text": shown,
            "marks": [{"type": "link", "attrs": {"href": to}}],
        }),
    });
    nodes.collect()
}

pub(super) fn paragraph(lines: &[&str]) -> Value {
    let mut content = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if at > 0 {
            content.push(json!({"type": "hardBreak"}));
        }
        content.extend(inline(line));
    }
    json!({"type": "paragraph", "content": content})
}

pub fn from_text(text: &str) -> Value {
    let mut blocks = Vec::new();
    let mut open: Vec<&str> = Vec::new();
    let mut room = MAX_CHARS;
    for line in text.lines().take(MAX_LINES) {
        let line = line.trim_end();
        if line.len() > room {
            break;
        }
        room -= line.len();
        if !line.is_empty() {
            open.push(line);
        } else if !open.is_empty() {
            blocks.push(paragraph(&open));
            open.clear();
        }
    }
    if !open.is_empty() {
        blocks.push(paragraph(&open));
    }
    if blocks.is_empty() {
        return super::empty();
    }
    json!({"type": "doc", "content": blocks})
}

fn is_introduction(line: &str) -> bool {
    let line = line.trim();
    let lower = line.to_lowercase();
    let ours = lower.ends_with(" utc:") && lower.contains("@") && lower.contains(">, ");
    let ends = ours || lower.ends_with("wrote:") || lower.ends_with("schrieb:");
    ends && line.chars().count() < 300
}

fn starts_quote(lines: &[&str], at: usize) -> bool {
    let line = lines[at].trim();
    let lower = line.to_lowercase();
    if SEPARATORS.iter().any(|one| lower.starts_with(one)) {
        return true;
    }
    if is_introduction(line) {
        return true;
    }
    let next = lines.get(at + 1).map_or("", |next| next.trim());
    let opens = lower.starts_with("on ") || lower.starts_with("am ");
    if opens && is_introduction(next) {
        return true;
    }
    line.starts_with('>')
        && lines[at..].iter().all(|rest| {
            let rest = rest.trim();
            rest.is_empty() || rest.starts_with('>')
        })
}

pub fn split(text: &str) -> (&str, &str) {
    let lines: Vec<&str> = text.lines().collect();
    let from = (0..lines.len()).find(|at| starts_quote(&lines, *at));
    let Some(from) = from else {
        return (text, "");
    };
    let mut place = 0;
    for line in text.split_inclusive('\n').take(from) {
        place += line.len();
    }
    let (own, quoted) = text.split_at(place);
    if own.trim().is_empty() {
        return (text, "");
    }
    (own.trim_end(), quoted)
}

const WROTE: [(&str, &str); 2] = [("On ", " wrote:"), ("Am ", " schrieb")];

fn before_heading(preview: &str) -> Option<usize> {
    let at = preview.find(" UTC: >")?;
    let from = preview[..at].rfind(" <").or_else(|| preview.find('<'))?;
    let sentence = preview[..from].rfind(['.', '!', '?', ':', ')']);
    Some(sentence.map_or(from, |end| end + 1))
}

pub fn lead(preview: &str) -> &str {
    let mut end = before_heading(preview).unwrap_or(preview.len());
    for (start, close) in WROTE {
        let Some(at) = preview.find(close) else {
            continue;
        };
        if let Some(from) = preview[..at].rfind(start) {
            end = end.min(from);
        }
    }
    match preview[..end].trim_end() {
        "" => preview,
        own => own,
    }
}
