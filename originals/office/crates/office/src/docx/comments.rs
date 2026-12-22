use std::collections::HashMap;

use super::Analysis;
use super::emit::emit_block;
use super::nodes::children;
use crate::content_types::ensure_override;
use crate::error::{OfficeError, Result};
use crate::model::{DocComment, DocumentModel};
use crate::package::Package;
use crate::rels::resolve_target;
use crate::xml::{container, escape_attr, parse_xml, to_xml};

const NS: &str = "xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\" xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\" xmlns:w14=\"http://schemas.microsoft.com/office/word/2010/wordml\" xmlns:w15=\"http://schemas.microsoft.com/office/word/2012/wordml\" mc:Ignorable=\"w14 w15\"";
const REL_COMMENTS: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/comments";
const REL_EXTENDED: &str =
    "http://schemas.microsoft.com/office/2011/relationships/commentsExtended";
const TYPE_COMMENTS: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.comments+xml";
const TYPE_EXTENDED: &str =
    "application/vnd.openxmlformats-officedocument.wordprocessingml.commentsExtended+xml";
const W14: &str = "http://schemas.microsoft.com/office/word/2010/wordml";
const MAX_COMMENTS: usize = 5000;

fn same(a: &DocComment, b: &DocComment) -> bool {
    a.author == b.author && a.date == b.date && a.doc == b.doc
}

fn para_ids(comments: &[DocComment], taken: &[String]) -> HashMap<String, String> {
    let mut used: Vec<String> = taken.to_vec();
    let mut out = HashMap::new();
    let mut next = 0x2A00_0000u32;
    for comment in comments {
        let id = match &comment.para_id {
            Some(known) => known.clone(),
            None => loop {
                next += 1;
                let candidate = format!("{next:08X}");
                if !used.contains(&candidate) {
                    break candidate;
                }
            },
        };
        used.push(id.clone());
        out.insert(comment.id.clone(), id);
    }
    out
}

fn comment_xml(
    package: &mut Package,
    analysis: &mut Analysis,
    part: &str,
    comment: &DocComment,
    para: &str,
) -> Result<String> {
    let saved = analysis.ctx.enter(package, part)?;
    let mut blocks = Vec::new();
    for node in children(&comment.doc) {
        blocks.push(to_xml(&emit_block(node, &mut analysis.ctx)?));
    }
    analysis.ctx.leave(package, saved)?;
    if blocks.is_empty() {
        blocks.push("<w:p/>".to_owned());
    }
    if let Some(last) = blocks.last_mut() {
        if let Some(rest) = last.strip_prefix("<w:p/>") {
            *last = format!("<w:p w14:paraId=\"{para}\"/>{rest}");
        } else if let Some(rest) = last.strip_prefix("<w:p>") {
            *last = format!("<w:p w14:paraId=\"{para}\">{rest}");
        } else if let Some(rest) = last.strip_prefix("<w:p ") {
            *last = format!("<w:p w14:paraId=\"{para}\" {rest}");
        }
    }
    let mut id = String::new();
    escape_attr(&comment.id, &mut id);
    let mut author = String::new();
    escape_attr(&comment.author, &mut author);
    let date = comment.date.as_deref().map_or(String::new(), |date| {
        let mut out = String::new();
        escape_attr(date, &mut out);
        format!(" w:date=\"{out}\"")
    });
    Ok(format!(
        "<w:comment w:id=\"{id}\" w:author=\"{author}\"{date}>{}</w:comment>",
        blocks.concat()
    ))
}

fn comments_part(package: &mut Package, analysis: &mut Analysis) -> Result<String> {
    if let Some(rel) = analysis.ctx.rels.first_of("comments").cloned() {
        let part = resolve_target(&analysis.ctx.part, &rel.target);
        if package.contains(&part) {
            return Ok(part);
        }
    }
    let part = "word/comments.xml".to_owned();
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w:comments {NS}></w:comments>"
    );
    package.set(&part, xml.into_bytes())?;
    ensure_override(package, &part, TYPE_COMMENTS)?;
    analysis.ctx.rels.internal_id(REL_COMMENTS, "comments.xml");
    Ok(part)
}

fn ensure_w14(xml: String) -> String {
    if xml.contains("xmlns:w14=") {
        return xml;
    }
    let Some(at) = xml.find("<w:comments") else {
        return xml;
    };
    let insert = at + "<w:comments".len();
    let ignorable = if xml.contains("mc:Ignorable") || xml.contains("xmlns:mc=") {
        String::new()
    } else {
        " xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\"".to_owned()
    };
    format!(
        "{} xmlns:w14=\"{W14}\"{ignorable}{}",
        &xml[..insert],
        &xml[insert..]
    )
}

fn rewrite_comments(
    package: &mut Package,
    analysis: &mut Analysis,
    model: &DocumentModel,
    para: &HashMap<String, String>,
) -> Result<()> {
    let part = comments_part(package, analysis)?;
    let xml = ensure_w14(package.read_text(&part)?);
    let target = container(&xml, &["comments"])?;
    let originals = analysis.model.comments.clone();
    let mut pieces = String::new();
    let mut existing: Vec<String> = Vec::new();
    for span in &target.children {
        let text = span.slice(&xml);
        let element = parse_xml(text, &analysis.ctx.limits)?;
        let id = element.attr("id").unwrap_or_default().to_owned();
        existing.push(id.clone());
        let Some(current) = model.comments.iter().find(|c| c.id == id) else {
            continue;
        };
        let unchanged = originals
            .iter()
            .find(|c| c.id == id)
            .is_some_and(|original| same(original, current));
        if unchanged {
            pieces.push_str(text);
        } else {
            let para_id = para.get(&id).cloned().unwrap_or_default();
            pieces.push_str(&comment_xml(package, analysis, &part, current, &para_id)?);
        }
    }
    for comment in &model.comments {
        if existing.contains(&comment.id) {
            continue;
        }
        let para_id = para.get(&comment.id).cloned().unwrap_or_default();
        pieces.push_str(&comment_xml(package, analysis, &part, comment, &para_id)?);
    }
    let updated = format!(
        "{}{}{}",
        &xml[..target.content_start],
        pieces,
        &xml[target.content_end..]
    );
    package.set(&part, updated.into_bytes())
}

fn rewrite_extended(
    package: &mut Package,
    analysis: &mut Analysis,
    model: &DocumentModel,
    para: &HashMap<String, String>,
) -> Result<()> {
    let mut body = String::new();
    for comment in &model.comments {
        let Some(own) = para.get(&comment.id) else {
            continue;
        };
        let parent = comment
            .parent
            .as_ref()
            .and_then(|id| para.get(id))
            .map_or(String::new(), |p| format!(" w15:paraIdParent=\"{p}\""));
        body.push_str(&format!(
            "<w15:commentEx w15:paraId=\"{own}\"{parent} w15:done=\"{}\"/>",
            u8::from(comment.resolved)
        ));
    }
    let xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<w15:commentsEx {NS}>{body}</w15:commentsEx>"
    );
    let existing = analysis
        .ctx
        .rels
        .first_of("commentsExtended")
        .cloned()
        .map(|rel| resolve_target(&analysis.ctx.part, &rel.target))
        .filter(|part| package.contains(part));
    let part = match existing {
        Some(part) => part,
        None => {
            analysis
                .ctx
                .rels
                .internal_id(REL_EXTENDED, "commentsExtended.xml");
            "word/commentsExtended.xml".to_owned()
        }
    };
    package.set(&part, xml.into_bytes())?;
    ensure_override(package, &part, TYPE_EXTENDED)
}

fn taken_para_ids(package: &mut Package, analysis: &Analysis) -> Vec<String> {
    let mut out: Vec<String> = analysis
        .model
        .comments
        .iter()
        .filter_map(|c| c.para_id.clone())
        .collect();
    if let Ok(text) = package.read_text(&analysis.ctx.part) {
        for part in text.split("w14:paraId=\"").skip(1) {
            if let Some(id) = part.split('"').next() {
                out.push(id.to_owned());
            }
        }
    }
    out
}

pub fn rewrite(
    package: &mut Package,
    analysis: &mut Analysis,
    model: &DocumentModel,
) -> Result<()> {
    if model.comments.len() > MAX_COMMENTS {
        return Err(OfficeError::Model("too many comments".into()));
    }
    let originals = &analysis.model.comments;
    let unchanged = originals.len() == model.comments.len()
        && originals.iter().zip(&model.comments).all(|(a, b)| {
            a.id == b.id && same(a, b) && a.parent == b.parent && a.resolved == b.resolved
        });
    if unchanged {
        return Ok(());
    }
    if model.comments.is_empty() && originals.is_empty() {
        return Ok(());
    }
    let taken = taken_para_ids(package, analysis);
    let para = para_ids(&model.comments, &taken);
    rewrite_comments(package, analysis, model, &para)?;
    rewrite_extended(package, analysis, model, &para)
}
