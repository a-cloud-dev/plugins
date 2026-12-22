use super::Analysis;
use super::emit::emit_block;
use super::nodes::children;
use crate::content_types::ensure_override;
use crate::error::{OfficeError, Result};
use crate::model::{DocumentModel, HeaderFooter};
use crate::package::Package;
use crate::xml::{Element, Node, container, parse_xml, to_xml};

const NS: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"";
const REL_BASE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
const TYPE_BASE: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.";

pub fn rewrite_existing(
    package: &mut Package,
    analysis: &mut Analysis,
    model: &DocumentModel,
) -> Result<()> {
    for header in &model.headers {
        let Some(found) = analysis
            .headers
            .iter()
            .find(|item| item.model.id == header.id)
        else {
            continue;
        };
        if found.model.doc == header.doc {
            continue;
        }
        let part = found.part.clone();
        let xml = package.read_text(&part)?;
        let root = parse_xml(&xml, &analysis.ctx.limits)?;
        let target = container(&xml, &[root.local_name()])?;
        let content = emit_part_blocks(package, analysis, &part, header)?;
        let updated = format!(
            "{}{}{}",
            &xml[..target.content_start],
            content,
            &xml[target.content_end..]
        );
        package.set(&part, updated.into_bytes())?;
    }
    Ok(())
}

fn emit_part_blocks(
    package: &mut Package,
    analysis: &mut Analysis,
    part: &str,
    header: &HeaderFooter,
) -> Result<String> {
    let saved = analysis.ctx.enter(package, part)?;
    let mut content = String::new();
    for node in children(&header.doc) {
        content.push_str(&to_xml(&emit_block(node, &mut analysis.ctx)?));
    }
    analysis.ctx.leave(package, saved)?;
    Ok(content)
}

fn free_part(package: &Package, kind: &str) -> String {
    let mut number = 1;
    while package.contains(&format!("word/{kind}{number}.xml")) {
        number += 1;
    }
    format!("word/{kind}{number}.xml")
}

fn create(package: &mut Package, analysis: &mut Analysis, header: &HeaderFooter) -> Result<String> {
    let kind = if header.kind == "footer" {
        "footer"
    } else {
        "header"
    };
    let part = free_part(package, kind);
    let root = if kind == "footer" { "w:ftr" } else { "w:hdr" };
    let content = emit_part_blocks(package, analysis, &part, header)?;
    let body = if content.is_empty() {
        "<w:p/>".to_owned()
    } else {
        content
    };
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<{root} {NS}>{body}</{root}>"
    );
    package.set(&part, xml.into_bytes())?;
    ensure_override(package, &part, &format!("{TYPE_BASE}{kind}+xml"))?;
    let target = part.strip_prefix("word/").unwrap_or(&part).to_owned();
    Ok(analysis
        .ctx
        .rels
        .internal_id(&format!("{REL_BASE}{kind}"), &target))
}

fn is_reference(node: &Node) -> bool {
    matches!(node, Node::Element(e) if matches!(e.local_name(), "headerReference" | "footerReference"))
}

fn reference(header: &HeaderFooter, rel_id: &str) -> Element {
    let name = if header.kind == "footer" {
        "w:footerReference"
    } else {
        "w:headerReference"
    };
    let mut element = Element::new(name);
    element.set_attr("w:type", &header.variant);
    element.set_attr("r:id", rel_id);
    element
}

fn add_title_page(section: &mut Element) {
    if section.child("titlePg").is_some() {
        return;
    }
    let before = [
        "textDirection",
        "bidi",
        "rtlGutter",
        "docGrid",
        "printerSettings",
    ];
    let at = section
        .children
        .iter()
        .position(|n| matches!(n, Node::Element(e) if before.contains(&e.local_name())))
        .unwrap_or(section.children.len());
    section
        .children
        .insert(at, Node::Element(Element::new("w:titlePg")));
}

fn ensure_even_and_odd(package: &mut Package, analysis: &Analysis) -> Result<()> {
    let Some(rel) = analysis.ctx.rels.first_of("settings").cloned() else {
        return Err(OfficeError::Model(
            "even headers need a settings part".into(),
        ));
    };
    let name = crate::rels::resolve_target(&analysis.ctx.part, &rel.target);
    let text = package.read_text(&name)?;
    if text.contains("evenAndOddHeaders") {
        return Ok(());
    }
    let marker = [
        "<w:characterSpacingControl",
        "<w:compat",
        "<w:rsids",
        "</w:settings>",
    ]
    .iter()
    .find_map(|m| text.find(m))
    .ok_or_else(|| OfficeError::Package("settings part".into()))?;
    let updated = format!(
        "{}<w:evenAndOddHeaders/>{}",
        &text[..marker],
        &text[marker..]
    );
    package.set(&name, updated.into_bytes())
}

pub fn section_with_headers(
    package: &mut Package,
    analysis: &mut Analysis,
    model: &DocumentModel,
) -> Result<Option<String>> {
    let Some(index) = analysis.section_index else {
        return Ok(None);
    };
    let known: Vec<String> = analysis
        .headers
        .iter()
        .map(|h| h.model.id.clone())
        .collect();
    let added: Vec<&HeaderFooter> = model
        .headers
        .iter()
        .filter(|h| !known.contains(&h.id))
        .collect();
    let removed: Vec<&String> = known
        .iter()
        .filter(|id| !model.headers.iter().any(|h| &h.id == *id))
        .collect();
    if added.is_empty() && removed.is_empty() {
        return Ok(None);
    }
    let span_xml = analysis.body.children[index]
        .slice(&analysis.xml)
        .to_owned();
    let mut section = parse_xml(&span_xml, &analysis.ctx.limits)?;
    section.children.retain(|node| {
        !(is_reference(node)
            && matches!(node, Node::Element(e) if e.attr("id").is_some_and(|id| removed.iter().any(|r| r.as_str() == id))))
    });
    let first = section
        .children
        .iter()
        .rposition(is_reference)
        .map_or(0, |i| i + 1);
    for (offset, header) in added.into_iter().enumerate() {
        let rel_id = create(package, analysis, header)?;
        section
            .children
            .insert(first + offset, Node::Element(reference(header, &rel_id)));
        if header.variant == "first" {
            add_title_page(&mut section);
        }
        if header.variant == "even" {
            ensure_even_and_odd(package, analysis)?;
        }
    }
    Ok(Some(to_xml(&section)))
}
