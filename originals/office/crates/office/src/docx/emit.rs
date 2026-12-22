use super::ctx::Ctx;
use super::nodes::attr_str;
use super::paragraph::emit_paragraph;
use super::table_emit::emit_table;
use crate::error::{OfficeError, Result};
use crate::model::DocNode;
use crate::xml::{Element, parse_xml};

pub fn emit_block(node: &DocNode, ctx: &mut Ctx) -> Result<Element> {
    let id = attr_str(node, "id").unwrap_or_default().to_owned();
    if !ctx.fresh
        && ctx.base.nodes.get(&id) == Some(node)
        && let Some(raw) = ctx.base.elements.get(&id)
    {
        ctx.open_list = None;
        return Ok(raw.clone());
    }
    if !matches!(node.kind.as_str(), "paragraph" | "heading") {
        ctx.open_list = None;
    }
    match node.kind.as_str() {
        "paragraph" | "heading" => emit_paragraph(node, ctx),
        "table" => emit_table(node, ctx),
        "pageBreak" => Ok(page_break()),
        "opaqueBlock" => {
            let reference = attr_str(node, "ref").unwrap_or_default();
            let xml = ctx.opaques.get(reference).ok_or_else(|| {
                OfficeError::Model(format!("unknown opaque reference {reference}"))
            })?;
            parse_xml(xml, &ctx.limits)
        }
        other => Err(OfficeError::Model(format!("unknown block node {other}"))),
    }
}

pub fn emit_blocks(nodes: &[DocNode], ctx: &mut Ctx) -> Result<Vec<Element>> {
    nodes.iter().map(|node| emit_block(node, ctx)).collect()
}

fn page_break() -> Element {
    let mut br = Element::new("w:br");
    br.set_attr("w:type", "page");
    let mut run = Element::new("w:r");
    run.push(br);
    let mut paragraph = Element::new("w:p");
    paragraph.push(run);
    paragraph
}
