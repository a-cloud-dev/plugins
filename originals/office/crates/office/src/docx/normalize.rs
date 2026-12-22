use crate::xml::{Element, Node, canonical};

const DROPPED: [&str; 2] = ["proofErr", "lastRenderedPageBreak"];
const PRESERVING: [&str; 4] = ["t", "delText", "instrText", "v"];
const PROPERTIES: [&str; 5] = ["pPr", "rPr", "trPr", "tcPr", "tblPr"];

fn is_blank_properties(element: &Element) -> bool {
    PROPERTIES.contains(&element.local_name())
        && element.children.is_empty()
        && element.attrs.is_empty()
}

pub fn normalized(element: &Element) -> String {
    let mut copy = element.clone();
    clean(&mut copy);
    canonical(&copy)
}

fn clean(element: &mut Element) {
    for node in &mut element.children {
        if let Node::Element(child) = node {
            clean(child);
        }
    }
    element.children.retain(|node| {
        !matches!(node, Node::Element(child) if DROPPED.contains(&child.local_name()) || is_blank_properties(child))
    });
    if !PRESERVING.contains(&element.local_name()) && element.attr("space") != Some("preserve") {
        element
            .children
            .retain(|node| !matches!(node, Node::Text(text) if text.trim().is_empty()));
    }
    if matches!(element.local_name(), "t" | "delText") {
        element.remove_attr("xml:space");
    }
    if element.local_name() == "rPr" && element.children.is_empty() {
        element.attrs.clear();
    }
    if element.local_name() == "rPr" {
        element.children.sort_by_key(|node| match node {
            Node::Element(child) => canonical(child),
            Node::Text(text) => text.clone(),
        });
    }
    let split = split_runs(std::mem::take(&mut element.children));
    element.children = merge_runs(split);
}

fn split_runs(children: Vec<Node>) -> Vec<Node> {
    let mut out = Vec::new();
    for node in children {
        match node {
            Node::Element(run) if run.local_name() == "r" => split_one(run, &mut out),
            other => out.push(other),
        }
    }
    out
}

fn split_one(run: Element, out: &mut Vec<Node>) {
    let rpr = run.child("rPr").filter(|r| !r.children.is_empty()).cloned();
    let contents: Vec<&Element> = run.elements().filter(|e| e.local_name() != "rPr").collect();
    if contents.is_empty() {
        return;
    }
    for content in contents {
        let mut single = Element::new(&run.name);
        if let Some(rpr) = &rpr {
            single.push(rpr.clone());
        }
        single.push(content.clone());
        out.push(Node::Element(single));
    }
}

fn text_run(element: &Element) -> Option<(String, String, String)> {
    if element.local_name() != "r" {
        return None;
    }
    let rpr = element.child("rPr").map(canonical).unwrap_or_default();
    let content = element.elements().find(|e| e.local_name() != "rPr")?;
    matches!(content.local_name(), "t" | "delText")
        .then(|| (rpr, content.local_name().to_owned(), content.text()))
}

fn merge_runs(children: Vec<Node>) -> Vec<Node> {
    let mut out: Vec<Node> = Vec::new();
    for node in children {
        let merged = match (out.last_mut(), &node) {
            (Some(Node::Element(previous)), Node::Element(current)) => {
                match (text_run(previous), text_run(current)) {
                    (Some(a), Some(b)) if a.0 == b.0 && a.1 == b.1 => {
                        append(previous, &b.2);
                        true
                    }
                    _ => false,
                }
            }
            _ => false,
        };
        if !merged && !is_empty_text(&node) {
            out.push(node);
        }
    }
    out
}

fn is_empty_text(node: &Node) -> bool {
    matches!(node, Node::Element(e) if text_run(e).is_some_and(|(_, _, text)| text.is_empty()))
}

fn append(run: &mut Element, text: &str) {
    for node in &mut run.children {
        if let Node::Element(content) = node
            && matches!(content.local_name(), "t" | "delText")
        {
            content.children.push(Node::Text(text.to_owned()));
        }
    }
}
