use std::collections::BTreeSet;

use acloud::prelude::*;
use acloud::serde_json::{Value, to_string};

const MOST_BYTES: usize = 24 * 1024;
const MOST_CHARACTERS: usize = 5_000;
const MOST_DEPTH: usize = 16;
const MOST_MENTIONED: usize = 50;
const KINDS: [&str; 10] = [
    "paragraph",
    "text",
    "mention",
    "hardBreak",
    "bulletList",
    "orderedList",
    "listItem",
    "blockquote",
    "codeBlock",
    "heading",
];
const MARKS: [&str; 7] = [
    "bold",
    "italic",
    "strike",
    "code",
    "underline",
    "link",
    "highlight",
];
const WAYS: [&str; 3] = ["https://", "http://", "mailto:"];

#[derive(Debug, Default)]
pub struct Said {
    pub mentioned: BTreeSet<String>,
    characters: usize,
}

pub fn read(body: &Value) -> Result<Said> {
    let mut said = Said::default();
    let is_light = to_string(body)?.len() <= MOST_BYTES;
    let is_plain = is_light && body["type"] == "doc" && all(body, 1, &mut said);
    let fits = (1..=MOST_CHARACTERS).contains(&said.characters);
    if is_plain && fits && said.mentioned.len() <= MOST_MENTIONED {
        Ok(said)
    } else {
        Err(Error::invalid("this comment is empty or too long"))
    }
}

fn all(node: &Value, depth: usize, said: &mut Said) -> bool {
    let inside = node["content"].as_array().map_or(&[][..], Vec::as_slice);
    depth <= MOST_DEPTH && inside.iter().all(|one| is_plain(one, depth, said))
}

fn is_plain(node: &Value, depth: usize, said: &mut Said) -> bool {
    let kind = node["type"].as_str().unwrap_or_default();
    match kind {
        "text" => {
            let text = node["text"].as_str().unwrap_or_default();
            said.characters += text.trim().chars().count();
        }
        "mention" => {
            let person = &node["attrs"]["userId"];
            said.characters += 1;
            said.mentioned
                .extend(person.as_i64().map(|id| id.to_string()));
        }
        _ => {}
    }
    let marks = node["marks"].as_array().map_or(&[][..], Vec::as_slice);
    KINDS.contains(&kind) && marks.iter().all(is_plain_mark) && all(node, depth + 1, said)
}

fn is_plain_mark(mark: &Value) -> bool {
    let kind = mark["type"].as_str().unwrap_or_default();
    let href = mark["attrs"]["href"].as_str().unwrap_or_default();
    let href = href.to_ascii_lowercase();
    MARKS.contains(&kind) && (kind != "link" || WAYS.iter().any(|way| href.starts_with(way)))
}

#[cfg(test)]
mod tests {
    use acloud::serde_json::json;

    use super::*;

    fn doc(inside: Value) -> Value {
        json!({ "type": "doc", "content": [{ "type": "paragraph", "content": inside }] })
    }

    fn linked(href: &str) -> Value {
        let link = json!({ "type": "link", "attrs": { "href": href } });
        doc(json!([{ "type": "text", "text": "look", "marks": [link] }]))
    }

    #[test]
    fn who_is_mentioned_is_found() -> Result<()> {
        let mention = json!({ "type": "mention", "attrs": { "userId": 7, "label": "Mara" } });

        assert!(read(&doc(json!([mention])))?.mentioned.contains("7"));
        Ok(())
    }

    #[test]
    fn nothing_strange_is_taken() {
        let picture = doc(json!([{ "type": "image", "attrs": { "src": "https://x.example" } }]));
        let long = doc(json!([{ "type": "text", "text": "a".repeat(5_001) }]));
        let mut deep = json!({ "type": "text", "text": "a" });
        for _ in 0..40 {
            deep = json!({ "type": "blockquote", "content": [deep] });
        }
        let empty = doc(json!([{ "type": "text", "text": "  " }]));

        for body in [picture, long, doc(json!([deep])), empty, json!("text")] {
            assert!(read(&body).is_err());
        }
        assert!(read(&linked("javascript:alert(1)")).is_err());
        assert!(read(&linked("https://example.com")).is_ok());
    }
}
