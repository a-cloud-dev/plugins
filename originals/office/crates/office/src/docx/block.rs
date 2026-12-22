use serde_json::json;

use super::ctx::Ctx;
use super::emit::emit_block;
use super::nodes::{attrs_of, with_attrs};
use super::normalize::normalized;
use super::paragraph::import_paragraph;
use super::table::import_table;
use crate::model::DocNode;
use crate::xml::{Element, to_xml};

pub fn opaque_block(
    element: &Element,
    id: &str,
    label: &str,
    raw: Option<String>,
    ctx: &mut Ctx,
) -> DocNode {
    let reference = ctx.opaques.add(raw.unwrap_or_else(|| to_xml(element)));
    let mut attrs = attrs_of(&[
        ("id", json!(id)),
        ("label", json!(label)),
        ("ref", json!(reference)),
    ]);
    let text: String = element.text().chars().take(200).collect();
    if !text.trim().is_empty() {
        attrs.insert("text".into(), json!(text));
    }
    with_attrs("opaqueBlock", attrs)
}

fn is_page_break(paragraph: &Element) -> bool {
    let mut parts = paragraph.elements();
    let (Some(run), None) = (parts.next(), parts.next()) else {
        return false;
    };
    let mut inner = run.elements();
    let (Some(br), None) = (inner.next(), inner.next()) else {
        return false;
    };
    paragraph.attrs.is_empty()
        && run.attrs.is_empty()
        && run.local_name() == "r"
        && br.local_name() == "br"
        && br.attrs.len() == 1
        && br.attr("type") == Some("page")
}

pub fn import_block(element: &Element, id: &str, raw: Option<String>, ctx: &mut Ctx) -> DocNode {
    ctx.why.clear();
    let mapped = match element.local_name() {
        "p" if is_page_break(element) => {
            Some(with_attrs("pageBreak", attrs_of(&[("id", json!(id))])))
        }
        "p" => import_paragraph(element, id, ctx),
        "tbl" => import_table(element, id, ctx),
        _ => None,
    };
    if let Some(node) = mapped
        && verify(element, &node, id, ctx)
    {
        ctx.base.elements.insert(id.to_owned(), element.clone());
        ctx.base.nodes.insert(id.to_owned(), node.clone());
        return node;
    }
    if ctx.why.is_empty() {
        let reason = if matches!(element.local_name(), "p" | "tbl") {
            "cannot map"
        } else {
            "not a paragraph or table"
        };
        ctx.why = reason.to_owned();
    }
    ctx.refusals.push((
        id.to_owned(),
        format!("{}: {}", element.local_name(), ctx.why),
    ));
    let label = match element.local_name() {
        "p" => "paragraph",
        "tbl" => "table",
        other => other,
    };
    opaque_block(element, id, label, raw, ctx)
}

fn verify(element: &Element, node: &DocNode, id: &str, ctx: &mut Ctx) -> bool {
    ctx.base.elements.insert(id.to_owned(), element.clone());
    ctx.base.nodes.insert(id.to_owned(), node.clone());
    let rels = ctx.rels.clone();
    let media = ctx.new_media.len();
    let lists = ctx.new_lists.clone();
    let open_list = ctx.open_list;
    ctx.fresh = true;
    let emitted = emit_block(node, ctx);
    ctx.fresh = false;
    ctx.rels = rels;
    ctx.new_media.truncate(media);
    ctx.new_lists = lists;
    ctx.open_list = open_list;
    let outcome = match emitted {
        Ok(rebuilt) => compare(&normalized(element), &normalized(&rebuilt)),
        Err(error) => Err(format!("cannot rebuild: {error}")),
    };
    match outcome {
        Ok(()) => true,
        Err(reason) => {
            ctx.why = reason;
            false
        }
    }
}

fn compare(original: &str, rebuilt: &str) -> Result<(), String> {
    if original == rebuilt {
        return Ok(());
    }
    let at = original
        .bytes()
        .zip(rebuilt.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    let start = original[..at].rfind('<').unwrap_or(0);
    let tag: String = original[start..]
        .chars()
        .skip(1)
        .take_while(|c| c.is_alphanumeric())
        .collect();
    let near: String = original[start..].chars().take(60).collect();
    Err(format!("differs at <{tag}> {near}"))
}

pub fn import_blocks(elements: &[&Element], prefix: &str, ctx: &mut Ctx) -> Vec<DocNode> {
    elements
        .iter()
        .enumerate()
        .map(|(index, element)| import_block(element, &format!("{prefix}.b{index}"), None, ctx))
        .collect()
}
