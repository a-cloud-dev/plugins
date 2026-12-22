use super::ctx::Ctx;
use super::image::{emit_existing, emit_new};
use super::nodes::{attr_str, mark_attr};
use super::runs::{is_wrapper, rpr_of_marks};
use crate::error::{OfficeError, Result};
use crate::model::{DocMark, DocNode};
use crate::xml::{Element, Node, parse_xml};

const HYPERLINK_REL: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink";

fn wrappers_of(node: &DocNode) -> Vec<DocMark> {
    let mut wrappers: Vec<DocMark> = node
        .marks
        .iter()
        .flatten()
        .filter(|m| is_wrapper(m))
        .cloned()
        .collect();
    let rank = |kind: &str| {
        ["link", "insertion", "deletion", "comment"]
            .iter()
            .position(|k| *k == kind)
    };
    wrappers.sort_by_key(|m| rank(&m.kind));
    wrappers
}

pub fn emit_inlines(nodes: &[DocNode], ctx: &mut Ctx) -> Result<Vec<Element>> {
    let mut out = Vec::new();
    let mut index = 0;
    while index < nodes.len() {
        let wrappers = wrappers_of(&nodes[index]);
        let mut end = index;
        while end < nodes.len() && wrappers_of(&nodes[end]) == wrappers {
            end += 1;
        }
        let mut runs = Vec::new();
        for node in &nodes[index..end] {
            runs.extend(emit_node(node, &wrappers, ctx)?);
        }
        out.push(wrap(runs, &wrappers, ctx)?);
        index = end;
    }
    Ok(out.into_iter().flatten().collect())
}

fn wrap(runs: Vec<Element>, wrappers: &[DocMark], ctx: &mut Ctx) -> Result<Vec<Element>> {
    let mut current = runs;
    for mark in wrappers.iter().rev() {
        let mut wrapper = match mark.kind.as_str() {
            "link" => link_element(mark, ctx),
            "insertion" => tracked("w:ins", mark),
            "deletion" => tracked("w:del", mark),
            _ => return Ok(current),
        };
        wrapper.children = current.into_iter().map(Node::Element).collect();
        current = vec![wrapper];
    }
    Ok(current)
}

fn link_element(mark: &DocMark, ctx: &mut Ctx) -> Element {
    let mut element = Element::new("w:hyperlink");
    let href = mark_attr(mark, "href")
        .and_then(|v| v.as_str())
        .unwrap_or_default();
    match href.strip_prefix('#') {
        Some(anchor) => element.set_attr("w:anchor", anchor),
        None => {
            let kept = mark_attr(mark, "rid")
                .and_then(|v| v.as_str())
                .filter(|rid| {
                    ctx.rels
                        .find(rid)
                        .is_some_and(|rel| rel.external && rel.target == href)
                });
            let id = match kept {
                Some(rid) => rid.to_owned(),
                None => ctx.rels.external_id(href, HYPERLINK_REL),
            };
            element.set_attr("r:id", &id);
        }
    }
    if let Some(title) = mark_attr(mark, "title").and_then(|v| v.as_str()) {
        element.set_attr("w:tooltip", title);
    }
    if let Some(history) = mark_attr(mark, "history").and_then(|v| v.as_str()) {
        element.set_attr("w:history", history);
    }
    element
}

fn tracked(name: &str, mark: &DocMark) -> Element {
    let mut element = Element::new(name);
    for key in ["id", "author", "date"] {
        if let Some(value) = mark_attr(mark, key).and_then(|v| v.as_str()) {
            element.set_attr(&format!("w:{key}"), value);
        }
    }
    if let Some(extra) = mark_attr(mark, "extra").and_then(|v| v.as_object()) {
        for (key, value) in extra {
            if let Some(text) = value.as_str() {
                element.set_attr(key, text);
            }
        }
    }
    element
}

fn emit_node(node: &DocNode, wrappers: &[DocMark], ctx: &mut Ctx) -> Result<Vec<Element>> {
    match node.kind.as_str() {
        "text" | "tab" | "hardBreak" => Ok(vec![emit_run(node, wrappers, ctx)?]),
        "image" => Ok(vec![emit_image(node, ctx)?]),
        "opaqueInline" => emit_opaque(node, ctx),
        "field" => emit_field(node, ctx),
        "commentAnchor" => Ok(emit_anchor(node)),
        other => Err(OfficeError::Model(format!("unknown inline node {other}"))),
    }
}

fn emit_anchor(node: &DocNode) -> Vec<Element> {
    let id = attr_str(node, "commentId").unwrap_or_default();
    if attr_str(node, "edge") == Some("start") {
        let mut start = Element::new("w:commentRangeStart");
        start.set_attr("w:id", id);
        return vec![start];
    }
    let mut end = Element::new("w:commentRangeEnd");
    end.set_attr("w:id", id);
    let mut style = Element::new("w:rStyle");
    style.set_attr("w:val", "CommentReference");
    let mut rpr = Element::new("w:rPr");
    rpr.push(style);
    let mut reference = Element::new("w:commentReference");
    reference.set_attr("w:id", id);
    let mut run = Element::new("w:r");
    run.push(rpr);
    run.push(reference);
    vec![end, run]
}

fn emit_opaque(node: &DocNode, ctx: &Ctx) -> Result<Vec<Element>> {
    let reference = attr_str(node, "ref").unwrap_or_default();
    let xml = ctx
        .opaques
        .get(reference)
        .ok_or_else(|| OfficeError::Model(format!("unknown opaque reference {reference}")))?;
    let root = parse_xml(xml, &ctx.limits)?;
    if root.name != "acloud:fields" {
        return Ok(vec![root]);
    }
    Ok(root.elements().cloned().collect())
}

fn emit_image(node: &DocNode, ctx: &mut Ctx) -> Result<Element> {
    if let Some(reference) = attr_str(node, "ref") {
        let original = ctx
            .opaques
            .get(reference)
            .ok_or_else(|| OfficeError::Model(format!("unknown opaque reference {reference}")))?
            .to_owned();
        let base = ctx.base_image(reference);
        return emit_existing(node, &original, base.as_ref(), ctx);
    }
    emit_new(node, ctx)
}

fn emit_run(node: &DocNode, wrappers: &[DocMark], ctx: &mut Ctx) -> Result<Element> {
    let marks = node.marks.clone().unwrap_or_default();
    let mut run = Element::new("w:r");
    if let Some(rpr) = rpr_of_marks(&marks, &ctx.opaques, &ctx.limits)? {
        run.push(rpr);
    }
    let deleted = wrappers.iter().any(|m| m.kind == "deletion");
    match node.kind.as_str() {
        "tab" => run.push(Element::new("w:tab")),
        "hardBreak" => run.push(Element::new("w:br")),
        _ => push_text(&mut run, node.text.as_deref().unwrap_or_default(), deleted),
    }
    Ok(run)
}

fn push_text(run: &mut Element, text: &str, deleted: bool) {
    let name = if deleted { "w:delText" } else { "w:t" };
    let mut buffer = String::new();
    for character in text.chars() {
        let separator = match character {
            '\t' => Some("w:tab"),
            '\n' => Some("w:br"),
            _ => None,
        };
        let Some(separator) = separator else {
            buffer.push(character);
            continue;
        };
        flush(run, name, &mut buffer);
        run.push(Element::new(separator));
    }
    flush(run, name, &mut buffer);
}

fn flush(run: &mut Element, name: &str, buffer: &mut String) {
    if buffer.is_empty() {
        return;
    }
    let mut element = Element::new(name);
    element.set_attr("xml:space", "preserve");
    element.children.push(Node::Text(std::mem::take(buffer)));
    run.push(element);
}

fn field_run(rpr: Option<&Element>, child: Element) -> Element {
    let mut run = Element::new("w:r");
    if let Some(rpr) = rpr {
        run.push(rpr.clone());
    }
    run.push(child);
    run
}

fn field_char(kind: &str) -> Element {
    let mut inner = Element::new("w:fldChar");
    inner.set_attr("w:fldCharType", kind);
    inner
}

fn emit_field(node: &DocNode, ctx: &Ctx) -> Result<Vec<Element>> {
    if let Some(reference) = attr_str(node, "ref")
        && ctx.opaques.get(reference).is_some()
    {
        return emit_opaque(node, ctx);
    }
    let kind = attr_str(node, "field").unwrap_or("PAGE");
    if !matches!(kind, "PAGE" | "NUMPAGES" | "SECTIONPAGES") {
        return Err(OfficeError::Model(format!("unknown field {kind}")));
    }
    let marks = node.marks.clone().unwrap_or_default();
    let rpr = rpr_of_marks(&marks, &ctx.opaques, &ctx.limits)?;
    let mut instruction = Element::new("w:instrText");
    instruction.set_attr("xml:space", "preserve");
    instruction.children.push(Node::Text(format!(" {kind} ")));
    let mut shown = Element::new("w:t");
    shown
        .children
        .push(Node::Text(attr_str(node, "text").unwrap_or("1").to_owned()));
    Ok(vec![
        field_run(rpr.as_ref(), field_char("begin")),
        field_run(rpr.as_ref(), instruction),
        field_run(rpr.as_ref(), field_char("separate")),
        field_run(rpr.as_ref(), shown),
        field_run(rpr.as_ref(), field_char("end")),
    ])
}
