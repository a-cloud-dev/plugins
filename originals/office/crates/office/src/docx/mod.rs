mod absent;
mod block;
mod borders;
mod comments;
mod ctx;
mod emit;
mod emit_inline;
mod export;
mod headers;
mod image;
mod inline;
mod lists;
mod nodes;
mod normalize;
mod opaque;
mod paragraph;
mod parts;
mod ppr;
mod runs;
mod styles;
mod table;
mod table_emit;
mod wrap;

use ctx::Ctx;
use nodes::{children, node};
use parts::HeaderPart;

pub use export::save;
pub use normalize::normalized;
pub use opaque::Opaques;

use crate::engine::Opened;
use crate::error::Result;
use crate::limits::Limits;
use crate::model::{DocNode, DocumentModel, KeptContent, OfficeModel};
use crate::package::Package;
use crate::rels::{Rels, main_part, resolve_target};
use crate::xml::{Container, container, parse_xml};

pub struct Analysis {
    pub ctx: Ctx,
    pub xml: String,
    pub body: Container,
    pub model: DocumentModel,
    pub headers: Vec<HeaderPart>,
    pub section_index: Option<usize>,
}

pub fn analyze(package: &mut Package, limits: &Limits) -> Result<Analysis> {
    let part = main_part(package, limits)?;
    let rels = Rels::read(package, &part, limits)?;
    let mut ctx = Ctx::new(&part, rels, *limits);
    read_styles(package, &mut ctx)?;
    let xml = package.read_text(&part)?;
    let body = container(&xml, &["document", "body"])?;
    let section_index = body
        .children
        .iter()
        .rposition(|span| crate::xml::local(&span.name) == "sectPr");
    let section = match section_index {
        Some(index) => Some(parse_xml(body.children[index].slice(&xml), limits)?),
        None => None,
    };
    let mut blocks = Vec::new();
    for (index, span) in body.children.iter().enumerate() {
        if Some(index) == section_index {
            continue;
        }
        let element = parse_xml(span.slice(&xml), limits)?;
        let raw = span.slice(&xml).to_owned();
        blocks.push(block::import_block(
            &element,
            &format!("b{index}"),
            Some(raw),
            &mut ctx,
        ));
    }
    let headers = parts::read_headers(package, section.as_ref(), &mut ctx)?;
    let comments = parts::read_comments(package, &mut ctx)?;
    let mut doc = node("doc");
    doc.content = Some(blocks);
    let model = DocumentModel {
        doc,
        styles: ctx.styles.styles.clone(),
        defaults: ctx.styles.defaults.clone().unwrap_or_else(default_defaults),
        page: parts::page_setup(section.as_ref()),
        headers: headers.iter().map(|h| h.model.clone()).collect(),
        comments,
        media: parts::media_list(package),
    };
    Ok(Analysis {
        ctx,
        xml,
        body,
        model,
        headers,
        section_index,
    })
}

fn default_defaults() -> crate::model::DocDefaults {
    crate::model::DocDefaults {
        font_family: "Calibri".into(),
        font_size: 11.0,
        paragraph: crate::model::ParagraphFormat::default(),
    }
}

fn read_styles(package: &mut Package, ctx: &mut Ctx) -> Result<()> {
    if let Some(rel) = ctx.rels.first_of("styles").cloned() {
        let name = resolve_target(&ctx.part, &rel.target);
        if package.contains(&name) {
            let root = parse_xml(&package.read_text(&name)?, &ctx.limits)?;
            ctx.styles = styles::StyleIndex::read(&root);
        }
    }
    if let Some(rel) = ctx.rels.first_of("numbering").cloned() {
        let name = resolve_target(&ctx.part, &rel.target);
        if package.contains(&name) {
            let root = parse_xml(&package.read_text(&name)?, &ctx.limits)?;
            ctx.numbering = styles::Numbering::read(&root);
        }
    }
    Ok(())
}

pub fn open(package: &mut Package, limits: &Limits) -> Result<Opened> {
    let analysis = analyze(package, limits)?;
    let kept = kept_content(package, &analysis);
    let read_only = protection(package, &analysis, limits)?;
    Ok(Opened {
        model: OfficeModel::Document(Box::new(analysis.model)),
        kept,
        read_only,
        has_macros: false,
    })
}

fn count_opaque(nodes: &[DocNode], found: &mut u64) {
    for item in nodes {
        if item.kind.starts_with("opaque") {
            *found += 1;
        }
        count_opaque(children(item), found);
    }
}

fn kept_content(package: &Package, analysis: &Analysis) -> Vec<KeptContent> {
    let mut out = Vec::new();
    let features = [
        ("word/charts/", "chart"),
        ("word/embeddings/", "embedded object"),
        ("word/diagrams/", "diagram"),
        ("word/vbaProject", "macros"),
        ("customXml/", "custom xml"),
        ("word/footnotes", "footnotes"),
        ("word/endnotes", "endnotes"),
        ("word/glossary/", "glossary"),
    ];
    for (prefix, feature) in features {
        let parts: Vec<String> = package
            .names()
            .into_iter()
            .filter(|n| n.starts_with(prefix))
            .collect();
        if let Some(first) = parts.first() {
            out.push(KeptContent {
                part: first.clone(),
                feature: feature.to_owned(),
                count: parts.len() as u64,
            });
        }
    }
    let mut opaque = 0;
    count_opaque(children(&analysis.model.doc), &mut opaque);
    if opaque > 0 {
        out.push(KeptContent {
            part: analysis.ctx.part.clone(),
            feature: "content shown as placeholder".into(),
            count: opaque,
        });
    }
    out
}

pub fn blank() -> Result<Vec<u8>> {
    lists::blank_document()
}

fn protection(
    package: &mut Package,
    analysis: &Analysis,
    limits: &Limits,
) -> Result<Option<String>> {
    let Some(rel) = analysis.ctx.rels.first_of("settings") else {
        return Ok(None);
    };
    let part = resolve_target(&analysis.ctx.part, &rel.target);
    if !package.contains(&part) {
        return Ok(None);
    }
    let root = parse_xml(&package.read_text(&part)?, limits)?;
    let enforced = root
        .child("documentProtection")
        .is_some_and(|p| matches!(p.attr("enforcement"), Some("1" | "true" | "on")));
    Ok(enforced.then(|| "document_protected".to_owned()))
}
