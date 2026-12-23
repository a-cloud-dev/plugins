use crate::places::{boxed, hex, place, quad_box, target};
use pdfcraft_render::{Annotation, AttachmentSource, DocInfo, FieldKind, OutlineItem, PageInfo};
use serde_json::{Value, json};

pub fn overview(info: &DocInfo) -> Value {
    json!({
        "pages": sheets(&info.pages),
        "bookmarks": bookmarks(&info.pages, &info.outline),
        "comments": comments(info),
        "links": links(info),
        "fields": fields(info),
        "attachments": attachments(info),
        "layers": layers(info),
        "about": about(info),
        "start": info.open_dest.map(|(page, view)| place(&info.pages, page, view)),
    })
}

fn sheets(pages: &[PageInfo]) -> Vec<Value> {
    pages
        .iter()
        .map(|page| json!({ "width": page.width, "height": page.height, "label": page.label, "turned": page.rotation }))
        .collect()
}

fn bookmarks(pages: &[PageInfo], items: &[OutlineItem]) -> Vec<Value> {
    items
        .iter()
        .map(|item| {
            let to = item
                .page
                .map(|page| place(pages, page, item.view))
                .or_else(|| item.action.as_ref().map(|to| target(pages, to)));
            json!({
                "title": item.title,
                "to": to,
                "open": item.open,
                "bold": item.bold,
                "italic": item.italic,
                "color": item.color.map(hex),
                "children": bookmarks(pages, &item.children),
            })
        })
        .collect()
}

fn comments(info: &DocInfo) -> Vec<Value> {
    info.annotations
        .iter()
        .filter_map(|note| {
            let page = info.pages.get(note.page)?;
            Some(comment(page, note))
        })
        .collect()
}

fn comment(page: &PageInfo, note: &Annotation) -> Value {
    let points: Vec<_> = note
        .points
        .iter()
        .map(|at| page.user_to_view(at[0], at[1]))
        .collect();
    let quads: Vec<_> = note
        .quads
        .iter()
        .map(|quad| quad_box(page, *quad))
        .collect();
    json!({
        "page": note.page,
        "index": note.index,
        "kind": note.subtype,
        "author": note.author,
        "text": note.contents,
        "changed": note.modified_pdf,
        "name": note.name,
        "answers": note.parent.map(|(page, index)| json!({ "page": page, "index": index })),
        "grouped": note.grouped,
        "box": boxed(page, note.shown_rect(page.rotation)),
        "color": note.color.map(hex),
        "state": note.state,
        "quads": quads,
        "points": points,
        "locked": note.locked,
        "intent": note.intent,
        "filled": note.fill_sign,
    })
}

fn links(info: &DocInfo) -> Vec<Value> {
    info.links
        .iter()
        .filter_map(|link| {
            let page = info.pages.get(link.page)?;
            let boxes: Vec<_> = if link.quads.is_empty() {
                vec![boxed(page, link.rect)]
            } else {
                link.quads.iter().map(|quad| quad_box(page, *quad)).collect()
            };
            Some(json!({ "page": link.page, "index": link.index, "boxes": boxes, "to": target(&info.pages, &link.target) }))
        })
        .collect()
}

fn fields(info: &DocInfo) -> Vec<Value> {
    info.fields
        .iter()
        .map(|field| {
            let place = field.page.and_then(|at| info.pages.get(at)).zip(field.rect);
            json!({
                "name": field.name,
                "kind": kind(field.kind),
                "value": field.value,
                "page": field.page,
                "box": place.map(|(page, rect)| boxed(page, rect)),
                "hint": field.tooltip,
            })
        })
        .collect()
}

fn kind(kind: FieldKind) -> &'static str {
    match kind {
        FieldKind::Text => "text",
        FieldKind::CheckBox => "check",
        FieldKind::Radio => "radio",
        FieldKind::PushButton => "button",
        FieldKind::Combo => "choice",
        FieldKind::List => "list",
        FieldKind::Signature => "signature",
        FieldKind::Unknown => "unknown",
    }
}

fn attachments(info: &DocInfo) -> Vec<Value> {
    info.attachments
        .iter()
        .map(|file| {
            let source = match &file.source {
                AttachmentSource::Document { key } => json!({ "key": key }),
                AttachmentSource::Annotation { page, index } => json!({ "page": page, "index": index }),
            };
            json!({ "name": file.name, "about": file.description, "size": file.size, "source": source })
        })
        .collect()
}

fn layers(info: &DocInfo) -> Vec<Value> {
    info.layers
        .iter()
        .map(|layer| json!({ "number": layer.id.0, "generation": layer.id.1, "name": layer.name, "shown": layer.visible }))
        .collect()
}

fn about(info: &DocInfo) -> Value {
    let fonts: Vec<_> = info
        .fonts
        .iter()
        .map(|font| json!({ "name": font.name, "kind": font.kind, "embedded": font.embedded, "instead": font.substitute }))
        .collect();
    json!({
        "title": info.title,
        "author": info.author,
        "subject": info.subject,
        "keywords": info.keywords,
        "creator": info.creator,
        "producer": info.producer,
        "version": info.pdf_version,
        "size": info.file_size,
        "locked": info.encrypted,
        "tagged": info.tagged,
        "scripts": info.has_javascript,
        "layoutForm": info.xfa.is_some(),
        "warnings": info.warnings,
        "fonts": fonts,
    })
}
