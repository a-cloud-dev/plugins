use serde_json::{Value, json};

use super::ctx::Ctx;
use super::image::simple_image;
use super::nodes::{attrs_of, mark, merge_text, text_node, with_attrs};
use super::runs::marks_of_rpr;
use crate::model::{DocMark, DocNode};
use crate::xml::{Element, Node, to_xml};

const SKIPPED: [&str; 3] = ["proofErr", "lastRenderedPageBreak", "pPr"];

pub fn import_inlines(paragraph: &Element, ctx: &mut Ctx) -> Option<Vec<DocNode>> {
    let mut out = Vec::new();
    walk(&paragraph.children, &[], ctx, &mut out)?;
    Some(merge_text(out))
}

fn walk(
    children: &[Node],
    wrappers: &[DocMark],
    ctx: &mut Ctx,
    out: &mut Vec<DocNode>,
) -> Option<()> {
    let mut elements = Vec::new();
    for node in children {
        match node {
            Node::Element(element) => elements.push(element),
            Node::Text(text) if text.trim().is_empty() => {}
            Node::Text(_) => {
                ctx.why = "text outside a run".to_owned();
                return None;
            }
        }
    }
    let mut index = 0;
    while index < elements.len() {
        let element = elements[index];
        index += 1;
        match element.local_name() {
            name if SKIPPED.contains(&name) => {}
            "r" if has_field_char(element) => {
                let Some((group, used)) = field_group(&elements[index - 1..]) else {
                    ctx.why = "field without an end".to_owned();
                    return None;
                };
                index += used - 1;
                out.push(opaque_group(&group, wrappers, ctx));
            }
            "r" => run(element, wrappers, ctx, out)?,
            "hyperlink" => {
                let Some(link) = link_mark(element, ctx) else {
                    ctx.why = "hyperlink with unusual attributes".to_owned();
                    return None;
                };
                let mut inner = wrappers.to_vec();
                inner.push(link);
                walk(&element.children, &inner, ctx, out)?;
            }
            "ins" | "del" => tracked(element, wrappers, ctx, out)?,
            "fldSimple" if element.attr("instr").and_then(page_field).is_some() => {
                let kind = element.attr("instr").and_then(page_field).unwrap_or("PAGE");
                out.push(field_node(
                    kind,
                    to_xml(element),
                    element.text(),
                    wrappers,
                    ctx,
                ));
            }
            _ => out.push(opaque_inline(element, wrappers, ctx)),
        }
    }
    Some(())
}

fn tracked(
    element: &Element,
    wrappers: &[DocMark],
    ctx: &mut Ctx,
    out: &mut Vec<DocNode>,
) -> Option<()> {
    let kind = if element.local_name() == "ins" {
        "insertion"
    } else {
        "deletion"
    };
    if wrappers.iter().any(|m| m.kind == kind) {
        ctx.why = "nested tracked change".to_owned();
        return None;
    }
    let mut inner = wrappers.to_vec();
    inner.push(tracked_mark(kind, element)?);
    walk(&element.children, &inner, ctx, out)
}

fn has_field_char(run: &Element) -> bool {
    run.child("fldChar").is_some()
}

fn field_char_kind(element: &Element) -> Option<&str> {
    element.child("fldChar")?.attr("fldCharType")
}

fn field_group<'a>(elements: &[&'a Element]) -> Option<(Vec<&'a Element>, usize)> {
    let mut depth = 0i32;
    for (offset, element) in elements.iter().enumerate() {
        if element.local_name() == "r" {
            match field_char_kind(element) {
                Some("begin") => depth += 1,
                Some("end") => depth -= 1,
                _ => {}
            }
        }
        if depth == 0 {
            return Some((elements[..=offset].to_vec(), offset + 1));
        }
    }
    None
}

fn opaque_group(group: &[&Element], wrappers: &[DocMark], ctx: &mut Ctx) -> DocNode {
    let inner: String = group.iter().map(|element| to_xml(element)).collect();
    let xml = format!("<acloud:fields>{inner}</acloud:fields>");
    let mut shown = String::new();
    let mut separated = false;
    for element in group {
        if field_char_kind(element) == Some("separate") {
            separated = true;
        } else if separated {
            shown.push_str(&element.child("t").map(Element::text).unwrap_or_default());
        }
    }
    let instruction: String = group
        .iter()
        .filter_map(|element| element.child("instrText"))
        .map(Element::text)
        .collect();
    match page_field(&instruction) {
        Some(kind) => field_node(kind, xml, shown, wrappers, ctx),
        None => opaque_node("field", xml, Some(shown), wrappers, ctx),
    }
}

fn page_field(instruction: &str) -> Option<&'static str> {
    match instruction
        .split_whitespace()
        .next()?
        .to_ascii_uppercase()
        .as_str()
    {
        "PAGE" => Some("PAGE"),
        "NUMPAGES" => Some("NUMPAGES"),
        "SECTIONPAGES" => Some("SECTIONPAGES"),
        _ => None,
    }
}

fn field_node(
    kind: &str,
    xml: String,
    shown: String,
    wrappers: &[DocMark],
    ctx: &mut Ctx,
) -> DocNode {
    let reference = ctx.opaques.add(xml);
    let attrs = attrs_of(&[
        ("field", json!(kind)),
        ("text", json!(shown)),
        ("ref", json!(reference)),
    ]);
    let mut node = with_attrs("field", attrs);
    node.marks = (!wrappers.is_empty()).then(|| wrappers.to_vec());
    node
}

fn opaque_node(
    label: &str,
    xml: String,
    text: Option<String>,
    wrappers: &[DocMark],
    ctx: &mut Ctx,
) -> DocNode {
    let reference = ctx.opaques.add(xml);
    let mut attrs = attrs_of(&[("label", json!(label)), ("ref", json!(reference))]);
    if let Some(text) = text.filter(|text| !text.is_empty()) {
        attrs.insert("text".into(), json!(text));
    }
    let mut node = with_attrs("opaqueInline", attrs);
    node.marks = (!wrappers.is_empty()).then(|| wrappers.to_vec());
    node
}

fn tag_comment(mut node: DocNode, element: &Element) -> DocNode {
    let label = element.local_name();
    if matches!(
        label,
        "commentRangeStart" | "commentRangeEnd" | "commentReference"
    ) && let (Some(id), Some(attrs)) = (element.attr("id"), node.attrs.as_mut())
    {
        attrs.insert("commentId".into(), json!(id));
    }
    node
}

fn opaque_inline(element: &Element, wrappers: &[DocMark], ctx: &mut Ctx) -> DocNode {
    let text = element.text();
    let node = opaque_node(
        element.local_name(),
        to_xml(element),
        Some(text),
        wrappers,
        ctx,
    );
    tag_comment(node, element)
}

fn link_mark(element: &Element, ctx: &Ctx) -> Option<DocMark> {
    let allowed = ["id", "anchor", "history", "tooltip"];
    if element
        .attrs
        .iter()
        .any(|(key, _)| !allowed.contains(&crate::xml::local(key)))
    {
        return None;
    }
    let mut rid = None;
    let href = match (element.attr("id"), element.attr("anchor")) {
        (Some(id), None) => {
            rid = Some(id.to_owned());
            ctx.rels.find(id)?.target.clone()
        }
        (None, Some(anchor)) => format!("#{anchor}"),
        _ => return None,
    };
    let mut attrs = attrs_of(&[("href", json!(href))]);
    if let Some(rid) = rid {
        attrs.insert("rid".into(), json!(rid));
    }
    if let Some(history) = element.attr("history") {
        attrs.insert("history".into(), json!(history));
    }
    if let Some(title) = element.attr("tooltip") {
        attrs.insert("title".into(), json!(title));
    }
    Some(mark("link", Some(attrs)))
}

fn tracked_mark(kind: &str, element: &Element) -> Option<DocMark> {
    let mut attrs = attrs_of(&[
        ("id", json!(element.attr("id")?)),
        ("author", json!(element.attr("author").unwrap_or_default())),
        ("date", json!(element.attr("date").unwrap_or_default())),
    ]);
    let extra: serde_json::Map<String, Value> = element
        .attrs
        .iter()
        .filter(|(key, _)| !["w:id", "w:author", "w:date"].contains(&key.as_str()))
        .filter(|(key, _)| !key.starts_with("xmlns"))
        .map(|(key, value)| (key.clone(), json!(value)))
        .collect();
    if !extra.is_empty() {
        attrs.insert("extra".into(), Value::Object(extra));
    }
    Some(mark(kind, Some(attrs)))
}

fn run(
    element: &Element,
    wrappers: &[DocMark],
    ctx: &mut Ctx,
    out: &mut Vec<DocNode>,
) -> Option<()> {
    let mut marks = marks_of_rpr(element.child("rPr"), &mut ctx.opaques);
    marks.extend(wrappers.iter().cloned());
    let deleted = wrappers.iter().any(|m| m.kind == "deletion");
    for child in element.elements() {
        match child.local_name() {
            "rPr" | "lastRenderedPageBreak" => {}
            "t" if !deleted => out.push(text_node(&child.text(), &marks)),
            "delText" if deleted => out.push(text_node(&child.text(), &marks)),
            "tab" if child.attrs.is_empty() => out.push(with_marks("tab", &marks)),
            "br" if child.attrs.is_empty() => out.push(with_marks("hardBreak", &marks)),
            "drawing" => out.push(drawing(element, child, wrappers, ctx)),
            "t" | "delText" => {
                ctx.why = "text in the wrong tracked-change context".to_owned();
                return None;
            }
            _ => out.push(opaque_run(element, child, wrappers, ctx)),
        }
    }
    Some(())
}

fn with_marks(kind: &str, marks: &[DocMark]) -> DocNode {
    let mut node = super::nodes::node(kind);
    node.marks = (!marks.is_empty()).then(|| marks.to_vec());
    node
}

fn drawing(run: &Element, drawing: &Element, wrappers: &[DocMark], ctx: &mut Ctx) -> DocNode {
    if let Some(mut image) = simple_image(drawing, ctx) {
        let reference = ctx.opaques.add(to_xml(&single_child_run(run, drawing)));
        if let Some(attrs) = image.attrs.as_mut() {
            attrs.insert("ref".into(), Value::String(reference));
        }
        image.marks = (!wrappers.is_empty()).then(|| wrappers.to_vec());
        ctx.base.images.insert(
            super::nodes::attr_str(&image, "ref")
                .unwrap_or_default()
                .to_owned(),
            image.clone(),
        );
        return image;
    }
    opaque_run(run, drawing, wrappers, ctx)
}

fn single_child_run(run: &Element, child: &Element) -> Element {
    let mut copy = Element::new(&run.name);
    copy.attrs = run.attrs.clone();
    if let Some(rpr) = run.child("rPr") {
        copy.push(rpr.clone());
    }
    copy.push(child.clone());
    copy
}

fn opaque_run(run: &Element, child: &Element, wrappers: &[DocMark], ctx: &mut Ctx) -> DocNode {
    let copy = single_child_run(run, child);
    let text = if child.local_name() == "sym" {
        Some("\u{25a1}".to_owned())
    } else {
        None
    };
    let node = opaque_node(&label_of(child), to_xml(&copy), text, wrappers, ctx);
    tag_comment(node, child)
}

fn label_of(child: &Element) -> String {
    match (child.local_name(), child.attr("type")) {
        ("br", Some("page")) => "pageBreak".into(),
        ("br", Some("column")) => "columnBreak".into(),
        ("drawing", _) => "drawing".into(),
        (name, _) => name.to_owned(),
    }
}
