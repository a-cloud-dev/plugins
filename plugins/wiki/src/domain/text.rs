use serde_json::{Value, json};

pub const MAX_DOCUMENT_BYTES: usize = 4 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 200_000;
const PAGE_PREFIX: &str = "/wiki/pages/";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extract {
    pub text: String,
    pub links: Vec<i64>,
    pub mentions: Vec<i64>,
}

pub fn blank_document() -> Value {
    json!({
        "kind": "document",
        "doc": {"type": "doc", "content": [{"type": "paragraph", "attrs": {"id": "n_first"}}]},
        "styles": [],
        "defaults": {"fontFamily": "", "fontSize": 11, "paragraph": {}},
        "page": {"width": 595.3, "height": 841.9, "margin": {"top": 72, "right": 72, "bottom": 72, "left": 72}, "landscape": false},
        "headers": [],
        "comments": [],
        "media": []
    })
}

pub fn is_valid_document(model: &Value) -> bool {
    model
        .get("doc")
        .and_then(|doc| doc.get("type"))
        .and_then(Value::as_str)
        == Some("doc")
        && serde_json::to_vec(model).is_ok_and(|bytes| bytes.len() <= MAX_DOCUMENT_BYTES)
}

fn page_id_of(href: &str) -> Option<i64> {
    let start = href.find(PAGE_PREFIX)? + PAGE_PREFIX.len();
    let digits: String = href[start..]
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

fn embed_text(node: &Value, out: &mut Extract) {
    for name in ["key", "name", "title"] {
        if let Some(text) = node
            .get("attrs")
            .and_then(|attrs| attrs.get(name))
            .and_then(Value::as_str)
        {
            out.text.push_str(text);
            out.text.push(' ');
        }
    }
}

fn text_node(node: &Value, out: &mut Extract) {
    if let Some(text) = node.get("text").and_then(Value::as_str)
        && out.text.chars().count() < MAX_TEXT_CHARS
    {
        out.text.push_str(text);
    }
    for mark in node
        .get("marks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let is_link = mark.get("type").and_then(Value::as_str) == Some("link");
        let href = mark
            .get("attrs")
            .and_then(|attrs| attrs.get("href"))
            .and_then(Value::as_str);
        if let (true, Some(id)) = (is_link, href.and_then(page_id_of))
            && !out.links.contains(&id)
        {
            out.links.push(id);
        }
    }
}

fn mention_node(node: &Value, out: &mut Extract) {
    let attrs = node.get("attrs");
    let Some(id) = attrs
        .and_then(|attrs| attrs.get("userId"))
        .and_then(Value::as_i64)
    else {
        return;
    };
    if !out.mentions.contains(&id) {
        out.mentions.push(id);
    }
    if let Some(label) = attrs
        .and_then(|attrs| attrs.get("label"))
        .and_then(Value::as_str)
    {
        out.text.push_str(label);
    }
}

fn walk(node: &Value, out: &mut Extract) {
    let kind = node.get("type").and_then(Value::as_str).unwrap_or_default();
    match kind {
        "text" => return text_node(node, out),
        "mention" => mention_node(node, out),
        "fileEmbed" | "issueEmbed" => embed_text(node, out),
        _ => {}
    }
    for child in node
        .get("content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        walk(child, out);
    }
    if !matches!(kind, "doc" | "") && node.get("content").is_some() {
        out.text.push(' ');
    }
}

pub fn repair_document(model: &mut Value) {
    if let Some(doc) = model.get_mut("doc") {
        repair_node(doc);
    }
}

fn repair_node(node: &mut Value) {
    if node.get("type").and_then(Value::as_str) == Some("text") {
        if !node.get("text").is_some_and(Value::is_string) {
            node["text"] = Value::String(" ".to_owned());
        }
        return;
    }
    if let Some(children) = node.get_mut("content").and_then(Value::as_array_mut) {
        children.iter_mut().for_each(repair_node);
    }
}

pub fn extract(model: &Value) -> Extract {
    let mut out = Extract::default();
    if let Some(doc) = model.get("doc") {
        walk(doc, &mut out);
    }
    out.text = out.text.split_whitespace().collect::<Vec<_>>().join(" ");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_nodes_without_text_are_repaired_to_a_space() {
        let mut model = json!({"doc": {"type": "doc", "content": [
            {"type": "paragraph", "content": [
                {"type": "text", "text": "Hello"},
                {"type": "text", "text": null},
                {"type": "text"}
            ]}
        ]}});
        repair_document(&mut model);
        let parts = &model["doc"]["content"][0]["content"];
        assert_eq!(parts[1]["text"], " ");
        assert_eq!(parts[2]["text"], " ");
        assert_eq!(parts[0]["text"], "Hello");
    }

    #[test]
    fn text_links_and_mentions_are_collected() {
        let model = json!({"doc": {"type": "doc", "content": [
            {"type": "paragraph", "content": [
                {"type": "text", "text": "See "},
                {"type": "text", "text": "plan", "marks": [{"type": "link", "attrs": {"href": "/wiki/pages/42"}}]},
                {"type": "mention", "attrs": {"userId": 7, "label": "@Ann"}}
            ]},
            {"type": "paragraph", "content": [{"type": "text", "text": "second"}]}
        ]}});
        let found = extract(&model);
        assert_eq!(found.text, "See plan@Ann second");
        assert_eq!(found.links, vec![42]);
        assert_eq!(found.mentions, vec![7]);
        assert!(is_valid_document(&model));
        let embeds = json!({"doc": {"type": "doc", "content": [
            {"type": "issueEmbed", "attrs": {"key": "WEB-12", "title": "Login fails", "href": "/projects/WEB/issues/WEB-12"}},
            {"type": "fileEmbed", "attrs": {"name": "plan.pdf", "href": "/files/1"}}
        ]}});
        assert_eq!(extract(&embeds).text, "WEB-12 Login fails plan.pdf");
        assert!(!is_valid_document(&json!({"doc": {"type": "x"}})));
    }
}
