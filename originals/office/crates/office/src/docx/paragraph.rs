use serde_json::{Value, json};

use super::ctx::Ctx;
use super::emit_inline::emit_inlines;
use super::inline::import_inlines;
use super::nodes::{attr, attr_str, attrs_of, children, set, with_attrs};
use super::ppr;
use crate::error::Result;
use crate::model::{Attrs, DocNode};
use crate::xml::{Element, Node};

pub fn import_paragraph(element: &Element, id: &str, ctx: &mut Ctx) -> Option<DocNode> {
    let content = import_inlines(element, ctx)?;
    let properties = element.child("pPr");
    let mut attrs = attrs_of(&[("id", json!(id))]);
    let mut kind = "paragraph";
    if let Some(properties) = properties {
        if let Some(style) = ppr::style_id(properties) {
            if let Some(level) = ctx.styles.heading_level(&style) {
                kind = "heading";
                set(&mut attrs, "level", json!(level));
            }
            set(&mut attrs, "styleId", json!(style));
        }
        fill_format(properties, &mut attrs, ctx);
    }
    let mut node = with_attrs(kind, attrs);
    node.content = Some(content);
    Some(node)
}

fn fill_format(properties: &Element, attrs: &mut Attrs, ctx: &Ctx) {
    if let Some(align) = ppr::align(properties) {
        set(attrs, "align", json!(align));
    }
    if let Some(indent) = ppr::indent(properties) {
        set(attrs, "indent", indent);
    }
    if let Some(spacing) = ppr::spacing(properties) {
        set(attrs, "spacing", spacing);
    }
    if let Some((num, level)) = ppr::numbering(properties).filter(|(num, _)| *num != 0) {
        let (format, text, start) =
            ctx.numbering
                .describe(num, level)
                .unwrap_or((String::new(), String::new(), 1));
        let kind = if format == "bullet" {
            "bullet"
        } else {
            "ordered"
        };
        set(
            attrs,
            "list",
            json!({"numId": num, "level": level, "kind": kind, "format": format, "text": text, "start": start}),
        );
    }
}

fn list_ids(value: Option<&Value>) -> Option<(i64, i64)> {
    let value = value?;
    let level = value.get("level").and_then(Value::as_i64).unwrap_or(0);
    Some((
        value.get("numId").and_then(Value::as_i64).unwrap_or(0),
        level,
    ))
}

pub fn emit_paragraph(node: &DocNode, ctx: &mut Ctx) -> Result<Element> {
    let id = attr_str(node, "id").unwrap_or_default().to_owned();
    let base_element = ctx.base.elements.get(&id).cloned();
    let base_node = ctx.base.nodes.get(&id).cloned();
    let mut paragraph = Element::new("w:p");
    let mut properties = Element::new("w:pPr");
    if let Some(base) = &base_element {
        paragraph.attrs = base.attrs.clone();
        if let Some(existing) = base.child("pPr") {
            properties = existing.clone();
        }
    }
    apply_attrs(node, base_node.as_ref(), &mut properties, ctx);
    let starts_new_list =
        attr(node, "list").is_some_and(|l| l.get("numId").is_none_or(Value::is_null));
    if !starts_new_list {
        ctx.open_list = None;
    }
    if !properties.children.is_empty() {
        paragraph.push(properties);
    }
    for element in emit_inlines(children(node), ctx)? {
        paragraph.children.push(Node::Element(element));
    }
    Ok(paragraph)
}

fn changed(node: &DocNode, base: Option<&DocNode>, key: &str) -> bool {
    base.is_none_or(|b| attr(b, key) != attr(node, key))
}

fn apply_attrs(node: &DocNode, base: Option<&DocNode>, properties: &mut Element, ctx: &mut Ctx) {
    if changed(node, base, "styleId")
        || changed(node, base, "level")
        || base.is_some_and(|b| b.kind != node.kind)
    {
        let style = match (attr_str(node, "styleId"), node.kind.as_str()) {
            (Some(style), _) => Some(style.to_owned()),
            (None, "heading") => {
                let level = attr(node, "level")
                    .and_then(Value::as_u64)
                    .unwrap_or(1)
                    .clamp(1, 9) as u8;
                Some(ctx.styles.id_of_heading(level))
            }
            _ => None,
        };
        ppr::set_style(properties, style.as_deref());
    }
    if changed(node, base, "align") {
        ppr::set_align(properties, attr_str(node, "align"));
    }
    if changed(node, base, "indent") {
        ppr::set_indent(properties, attr(node, "indent").filter(|v| !v.is_null()));
    }
    if changed(node, base, "spacing") {
        ppr::set_spacing(properties, attr(node, "spacing").filter(|v| !v.is_null()));
    }
    if changed(node, base, "list") {
        let wanted = attr(node, "list").filter(|v| !v.is_null());
        let ids = list_ids(wanted).map(|(num, level)| {
            if num == 0 {
                (ctx.allocate_list(wanted, level), level)
            } else {
                (num, level)
            }
        });
        ppr::set_numbering(properties, ids);
    }
}
