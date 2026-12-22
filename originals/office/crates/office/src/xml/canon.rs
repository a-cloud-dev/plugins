use super::dom::{Element, Node, escape_attr, escape_text, local};

const TEXT_ELEMENTS: [&str; 4] = ["t", "delText", "instrText", "v"];

pub fn canonical(element: &Element) -> String {
    let mut out = String::new();
    write(element, false, &mut out);
    out
}

fn ignored_attr(name: &str) -> bool {
    let key = local(name);
    key.starts_with("rsid") || name.starts_with("xmlns") || key == "paraId" || key == "textId"
}

fn write(element: &Element, keep_space: bool, out: &mut String) {
    out.push('<');
    out.push_str(local(&element.name));
    let mut attrs: Vec<_> = element
        .attrs
        .iter()
        .filter(|(name, _)| !ignored_attr(name))
        .collect();
    attrs.sort();
    for (key, value) in attrs {
        out.push(' ');
        out.push_str(local(key));
        out.push_str("=\"");
        escape_attr(value, out);
        out.push('"');
    }
    out.push('>');
    let keep = keep_space
        || element.attr("space") == Some("preserve")
        || TEXT_ELEMENTS.contains(&element.local_name());
    for node in &element.children {
        match node {
            Node::Element(child) => write(child, keep, out),
            Node::Text(text) if keep => escape_text(text, out),
            Node::Text(text) if !text.trim().is_empty() => escape_text(text.trim(), out),
            Node::Text(_) => {}
        }
    }
    out.push_str("</");
    out.push_str(local(&element.name));
    out.push('>');
}
