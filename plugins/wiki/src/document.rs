use std::collections::BTreeSet;

use acloud::pages::DOCUMENT_BYTES;
use acloud::prelude::*;
use acloud::serde_json::{Map, Value, json, to_string};

use crate::language::refuse;

const MOST_DEPTH: usize = 32;
pub const PAGE_PREFIX: &str = "/apps/wiki/pages/";
pub const CHILDREN: &str = "/apps/wiki/children";
pub const UPLOAD: &str = "upload:";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extract {
    pub text: String,
    pub links: BTreeSet<i64>,
    pub mentions: BTreeSet<i64>,
    pub uploads: BTreeSet<String>,
    pub blocks: BTreeSet<String>,
}

pub fn blank() -> Value {
    json!({"type": "doc", "content": [{"type": "paragraph"}]})
}

pub fn check(doc: &Value) -> Result<()> {
    let is_document = doc["type"] == "doc" && doc["content"].is_array();
    let fits = to_string(doc)?.len() <= DOCUMENT_BYTES && depth(doc) <= MOST_DEPTH;
    if is_document && fits {
        return Ok(());
    }
    Err(refuse(
        "This is not a page text, or it is too long",
        "Das ist kein Seitentext, oder er ist zu lang",
    ))
}

fn depth(doc: &Value) -> usize {
    let mut most = 0;
    let mut open = vec![(doc, 1)];
    while let Some((node, level)) = open.pop() {
        most = most.max(level);
        if level > MOST_DEPTH {
            break;
        }
        for child in children(node) {
            open.push((child, level + 1));
        }
    }
    most
}

pub fn children(node: &Value) -> &[Value] {
    node["content"].as_array().map_or(&[], Vec::as_slice)
}

fn said_by(node: &Value) -> (&Value, &Value, &Value, Map<String, Value>) {
    let attrs = node["attrs"].as_object().into_iter().flatten();
    let said =
        attrs.filter(|(key, value)| !["id", "widths"].contains(&key.as_str()) && !value.is_null());
    let said = said.map(|(key, value)| (key.clone(), value.clone()));
    (&node["type"], &node["text"], &node["marks"], said.collect())
}

pub fn says_the_same(one: &Value, other: &Value) -> bool {
    let (inside, others) = (children(one), children(other));
    let widths = [one, other].map(|node| &node["attrs"]["widths"]);
    let is_as_wide = widths[0] == widths[1] || widths.contains(&&Value::Null);
    let mut pairs = inside.iter().zip(others);
    is_as_wide
        && said_by(one) == said_by(other)
        && inside.len() == others.len()
        && pairs.all(|(one, other)| says_the_same(one, other))
}

pub fn link_of(node: &Value) -> Option<&str> {
    let marks = node["marks"].as_array()?;
    let link = marks.iter().find(|mark| mark["type"] == "link")?;
    link["attrs"]["href"].as_str()
}

pub fn page_id_of(href: &str) -> Option<i64> {
    let at = href.find(PAGE_PREFIX)? + PAGE_PREFIX.len();
    let digits: String = href[at..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

fn is_block(kind: &str) -> bool {
    !matches!(
        kind,
        "text" | "mention" | "status" | "due" | "hardBreak" | "image" | "doc" | ""
    )
}

fn walk(node: &Value, out: &mut Extract) {
    let kind = node["type"].as_str().unwrap_or_default();
    let attrs = &node["attrs"];
    match kind {
        "text" => {
            out.text.push_str(node["text"].as_str().unwrap_or_default());
            out.links.extend(link_of(node).and_then(page_id_of));
        }
        "mention" => {
            out.mentions.extend(attrs["userId"].as_i64());
            out.text
                .push_str(attrs["label"].as_str().unwrap_or_default());
        }
        "status" => out
            .text
            .push_str(attrs["text"].as_str().unwrap_or_default()),
        "due" => out
            .text
            .push_str(attrs["date"].as_str().unwrap_or_default()),
        "hardBreak" => out.text.push(' '),
        "image" => {
            let source = attrs["src"].as_str().unwrap_or_default();
            out.uploads
                .extend(source.strip_prefix(UPLOAD).map(str::to_owned));
        }
        "appBlock" => {
            let key = attrs["key"].as_str().unwrap_or_default();
            out.links.extend(crate::blocks::page_in(key));
            out.blocks.insert(key.to_owned());
        }
        "fileEmbed" | "issueEmbed" => {
            for name in ["key", "name", "title"] {
                if let Some(text) = attrs[name].as_str() {
                    out.text.push_str(text);
                    out.text.push(' ');
                }
            }
        }
        _ => {}
    }
    for child in children(node) {
        walk(child, out);
    }
    if is_block(kind) {
        out.text.push(' ');
    }
}

pub fn extract(doc: &Value) -> Extract {
    let mut out = Extract::default();
    walk(doc, &mut out);
    out.text = out.text.split_whitespace().collect::<Vec<_>>().join(" ");
    out
}

pub fn text_of(node: &Value) -> String {
    extract(node).text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_editor_adds_by_itself_is_no_change_but_a_moved_column_is() {
        let table = |attrs: Value, words: &str| json!({"type": "table", "attrs": attrs, "content": [{"type": "text", "text": words}]});
        let plain = table(json!({}), "a");
        let opened = table(
            json!({"id": "n_1", "align": null, "widths": [100, 200]}),
            "a",
        );
        let moved = table(json!({"widths": [150, 150]}), "a");
        assert!(says_the_same(&plain, &opened));
        assert!(!says_the_same(&opened, &moved));
        assert!(!says_the_same(&plain, &table(json!({"align": "end"}), "a")));
        assert!(!says_the_same(&plain, &table(json!({}), "b")));
    }

    #[test]
    fn text_links_mentions_and_pictures_are_collected() {
        let doc = json!({"type": "doc", "content": [
            {"type": "paragraph", "content": [
                {"type": "text", "text": "See "},
                {"type": "text", "text": "plan", "marks": [{"type": "link", "attrs": {"href": "/apps/wiki/pages/42"}}]},
                {"type": "mention", "attrs": {"userId": 7, "label": "@Ann"}}
            ]},
            {"type": "paragraph", "content": [{"type": "image", "attrs": {"src": "upload:abc"}}, {"type": "text", "text": "second"}]}
        ]});
        let found = extract(&doc);
        assert_eq!(found.text, "See plan@Ann second");
        assert_eq!(found.links, BTreeSet::from([42]));
        assert_eq!(found.mentions, BTreeSet::from([7]));
        assert_eq!(found.uploads, BTreeSet::from(["abc".to_owned()]));
    }
}
