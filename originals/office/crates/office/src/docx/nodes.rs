use std::collections::BTreeMap;

use serde_json::Value;

use crate::model::{Attrs, DocMark, DocNode};

pub fn node(kind: &str) -> DocNode {
    DocNode {
        kind: kind.to_owned(),
        ..DocNode::default()
    }
}

pub fn with_attrs(kind: &str, attrs: Attrs) -> DocNode {
    DocNode {
        kind: kind.to_owned(),
        attrs: Some(attrs),
        ..DocNode::default()
    }
}

pub fn text_node(text: &str, marks: &[DocMark]) -> DocNode {
    DocNode {
        kind: "text".into(),
        text: Some(text.to_owned()),
        marks: (!marks.is_empty()).then(|| marks.to_vec()),
        ..DocNode::default()
    }
}

pub fn mark(kind: &str, attrs: Option<Attrs>) -> DocMark {
    DocMark {
        kind: kind.to_owned(),
        attrs,
    }
}

pub fn attr<'a>(node: &'a DocNode, key: &str) -> Option<&'a Value> {
    node.attrs.as_ref()?.get(key)
}

pub fn attr_str<'a>(node: &'a DocNode, key: &str) -> Option<&'a str> {
    attr(node, key)?.as_str()
}

pub fn attr_f64(node: &DocNode, key: &str) -> Option<f64> {
    attr(node, key)?.as_f64()
}

pub fn mark_attr<'a>(mark: &'a DocMark, key: &str) -> Option<&'a Value> {
    mark.attrs.as_ref()?.get(key)
}

pub fn set(attrs: &mut Attrs, key: &str, value: Value) {
    attrs.insert(key.to_owned(), value);
}

pub fn attrs_of(pairs: &[(&str, Value)]) -> Attrs {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), value.clone()))
        .collect::<BTreeMap<_, _>>()
}

pub fn children(node: &DocNode) -> &[DocNode] {
    node.content.as_deref().unwrap_or(&[])
}

pub fn merge_text(nodes: Vec<DocNode>) -> Vec<DocNode> {
    let mut out: Vec<DocNode> = Vec::new();
    for node in nodes {
        match out.last_mut() {
            Some(last)
                if last.kind == "text" && node.kind == "text" && last.marks == node.marks =>
            {
                if let (Some(a), Some(b)) = (last.text.as_mut(), node.text.as_ref()) {
                    a.push_str(b);
                }
            }
            _ => out.push(node),
        }
    }
    out
}
