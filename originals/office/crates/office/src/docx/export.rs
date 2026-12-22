use std::collections::HashMap;

use super::emit::emit_block;
use super::headers;
use super::image::mime_of;
use super::lists::add_lists;
use super::nodes::{attr_str, children};
use super::{Analysis, analyze};
use crate::content_types::ensure_default;
use crate::error::Result;
use crate::limits::Limits;
use crate::model::{DocNode, DocumentModel};
use crate::package::Package;
use crate::xml::to_xml;

fn span_index(id: &str) -> Option<usize> {
    id.strip_prefix('b')?.parse().ok()
}

pub fn save(package: &mut Package, model: &DocumentModel, limits: &Limits) -> Result<()> {
    let mut analysis = analyze(package, limits)?;
    let mut restored = model.clone();
    super::absent::restore_absent(&analysis.model, &mut restored);
    let model = &restored;
    headers::rewrite_existing(package, &mut analysis, model)?;
    let section = headers::section_with_headers(package, &mut analysis, model)?;
    rewrite_body(package, &mut analysis, model, section)?;
    super::comments::rewrite(package, &mut analysis, model)?;
    for media in std::mem::take(&mut analysis.ctx.new_media) {
        if let Some(extension) = media.part.rsplit('.').next() {
            ensure_default(package, extension, mime_of(&media.part))?;
        }
        package.set(&media.part, media.bytes)?;
    }
    add_lists(package, &mut analysis.ctx)?;
    analysis.ctx.rels.store(package, &analysis.ctx.part)
}

fn rewrite_body(
    package: &mut Package,
    analysis: &mut Analysis,
    model: &DocumentModel,
    section: Option<String>,
) -> Result<bool> {
    let originals: HashMap<&str, &DocNode> = children(&analysis.model.doc)
        .iter()
        .map(|node| (attr_str(node, "id").unwrap_or_default(), node))
        .collect();
    let expected: Vec<&str> = children(&analysis.model.doc)
        .iter()
        .map(|node| attr_str(node, "id").unwrap_or_default())
        .collect();
    let mut pieces = String::new();
    let mut ids = Vec::new();
    let mut touched = section.is_some();
    for node in children(&model.doc) {
        let id = attr_str(node, "id").unwrap_or_default();
        ids.push(id);
        let raw = originals
            .get(id)
            .filter(|original| **original == node)
            .and_then(|_| span_index(id))
            .and_then(|index| analysis.body.children.get(index));
        match raw {
            Some(span) => {
                analysis.ctx.open_list = None;
                pieces.push_str(span.slice(&analysis.xml));
            }
            None => {
                touched = true;
                pieces.push_str(&to_xml(&emit_block(node, &mut analysis.ctx)?));
            }
        }
    }
    if !touched && ids == expected {
        return Ok(false);
    }
    match (section, analysis.section_index) {
        (Some(section), _) => pieces.push_str(&section),
        (None, Some(index)) => pieces.push_str(analysis.body.children[index].slice(&analysis.xml)),
        (None, None) => {}
    }
    let xml = &analysis.xml;
    let updated = format!(
        "{}{}{}",
        &xml[..analysis.body.content_start],
        pieces,
        &xml[analysis.body.content_end..]
    );
    package.set(&analysis.ctx.part, updated.into_bytes())?;
    Ok(true)
}
