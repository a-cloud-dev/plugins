use std::sync::atomic::{AtomicU64, Ordering};

use acloud_office::{
    Fill, Limits, OfficeKind, OfficeModel, Package, Shape, Slide, SlideRun, TextBody,
};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

const MAX_DOC_DEPTH: usize = 32;
const MAX_DOC_CHARS: usize = 6000;

static NEXT_SHAPE_SEQ: AtomicU64 = AtomicU64::new(1);

pub fn detect_kind(name: &str, mime: &str) -> Option<OfficeKind> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".pptx") || mime.contains("presentationml") {
        Some(OfficeKind::Presentation)
    } else if lower.ends_with(".docx") || mime.contains("wordprocessingml") {
        Some(OfficeKind::Document)
    } else if lower.ends_with(".xlsx") || mime.contains("spreadsheetml") {
        Some(OfficeKind::Spreadsheet)
    } else {
        None
    }
}

pub fn inspect_office(kind: OfficeKind, bytes: Vec<u8>) -> Result<Value, String> {
    let opened = acloud_office::open(kind, bytes, &Limits::default()).map_err(|e| e.to_string())?;
    match opened.model {
        OfficeModel::Presentation(deck) => {
            let slides: Vec<Value> = deck
                .slides
                .iter()
                .enumerate()
                .map(|(idx, slide)| {
                    json!({
                        "slideNumber": idx + 1,
                        "shapeCount": slide.shapes.len(),
                        "texts": slide_texts(slide),
                        "hasImages": slide.shapes.iter().any(|s| matches!(s, Shape::Image { .. })),
                    })
                })
                .collect();
            Ok(json!({
                "kind": "presentation",
                "slideCount": deck.slides.len(),
                "slides": slides,
            }))
        }
        OfficeModel::Document(doc) => {
            let val = serde_json::to_value(&doc.doc).unwrap_or(Value::Null);
            Ok(json!({ "kind": "document", "text": doc_plain_text(&val) }))
        }
        OfficeModel::Spreadsheet(wb) => {
            let sheets: Vec<Value> = wb
                .sheets
                .iter()
                .map(|s| json!({ "name": s.name, "cells": s.cells.len() }))
                .collect();
            Ok(json!({ "kind": "spreadsheet", "sheets": sheets }))
        }
    }
}

fn doc_plain_text(value: &Value) -> String {
    let mut out = String::new();
    collect_doc_text(value, &mut out, 0);
    out
}

fn collect_doc_text(value: &Value, out: &mut String, depth: usize) {
    if depth >= MAX_DOC_DEPTH || out.len() >= MAX_DOC_CHARS {
        return;
    }
    if let Some(text) = value.get("text").and_then(Value::as_str) {
        let remaining = MAX_DOC_CHARS.saturating_sub(out.len());
        out.extend(text.chars().take(remaining));
    }
    if let Some(items) = value.get("content").and_then(Value::as_array) {
        for item in items {
            collect_doc_text(item, out, depth + 1);
            if out.len() >= MAX_DOC_CHARS {
                return;
            }
        }
        if !out.is_empty() && !out.ends_with('\n') && out.len() < MAX_DOC_CHARS {
            out.push('\n');
        }
    }
}

fn slide_texts(slide: &Slide) -> Vec<String> {
    slide
        .shapes
        .iter()
        .filter_map(|shape| match shape {
            Shape::Text { text, .. } => {
                let joined = body_text(text);
                (!joined.is_empty()).then_some(joined)
            }
            _ => None,
        })
        .collect()
}

fn body_text(body: &TextBody) -> String {
    body.paragraphs
        .iter()
        .map(|p| {
            p.runs
                .iter()
                .filter_map(|r| match r {
                    SlideRun::Text { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect::<String>()
        })
        .filter(|line| !line.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn render_slide_svg(bytes: Vec<u8>, slide_number: usize) -> Result<String, String> {
    let opened = acloud_office::open(OfficeKind::Presentation, bytes, &Limits::default())
        .map_err(|e| e.to_string())?;
    let OfficeModel::Presentation(deck) = opened.model else {
        return Err("not a presentation".to_owned());
    };
    let slide = deck
        .slides
        .get(slide_number.saturating_sub(1))
        .ok_or_else(|| format!("slide {slide_number} does not exist"))?;
    let w = (deck.size.cx.max(1) as f64) / 9525.0;
    let h = (deck.size.cy.max(1) as f64) / 9525.0;
    let bg = safe_color(fill_color(slide.background.as_ref())).unwrap_or("#ffffff");
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w:.1} {h:.1}\" width=\"960\" height=\"540\"><rect width=\"100%\" height=\"100%\" fill=\"{bg}\"/>"
    );
    for shape in &slide.shapes {
        render_shape(shape, &mut svg);
    }
    svg.push_str("</svg>");
    Ok(format!(
        "data:image/svg+xml;base64,{}",
        STANDARD.encode(svg)
    ))
}

fn fill_color(fill: Option<&Fill>) -> Option<&str> {
    match fill {
        Some(Fill::Solid { color, .. }) => Some(color.as_str()),
        Some(Fill::Opaque { color: Some(c), .. }) => Some(c.as_str()),
        _ => None,
    }
}

fn safe_color(raw: Option<&str>) -> Option<&str> {
    let color = raw?.trim();
    let hex = color.strip_prefix('#')?;
    let valid_len = matches!(hex.len(), 3 | 6 | 8);
    (valid_len && hex.chars().all(|c| c.is_ascii_hexdigit())).then_some(color)
}

fn safe_data_image(src: &str) -> bool {
    const ALLOWED: [&str; 4] = [
        "data:image/png;base64,",
        "data:image/jpeg;base64,",
        "data:image/webp;base64,",
        "data:image/gif;base64,",
    ];
    ALLOWED.iter().any(|prefix| src.starts_with(prefix))
}

fn render_shape(shape: &Shape, out: &mut String) {
    match shape {
        Shape::Image { base, src, .. } if safe_data_image(src) => {
            if let Some(g) = &base.geometry {
                let (x, y, cx, cy) = emu_rect(g.x, g.y, g.cx, g.cy);
                let safe_src = escape_xml(src);
                out.push_str(&format!(
                    "<image x=\"{x:.1}\" y=\"{y:.1}\" width=\"{cx:.1}\" height=\"{cy:.1}\" preserveAspectRatio=\"xMidYMid slice\" href=\"{safe_src}\"/>"
                ));
            }
        }
        Shape::Text {
            base, fill, text, ..
        } => {
            if let Some(g) = &base.geometry {
                let (x, y, cx, cy) = emu_rect(g.x, g.y, g.cx, g.cy);
                if let Some(c) = safe_color(fill_color(fill.as_ref())) {
                    out.push_str(&format!(
                        "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{cx:.1}\" height=\"{cy:.1}\" rx=\"4\" fill=\"{c}\"/>"
                    ));
                }
                let content = body_text(text);
                if !content.is_empty() {
                    render_text_lines(&content, x + 8.0, y + 24.0, out);
                }
            }
        }
        _ => {}
    }
}

fn render_text_lines(text: &str, x: f64, y: f64, out: &mut String) {
    for (idx, line) in text.lines().take(10).enumerate() {
        let ly = y + (idx as f64) * 22.0;
        let size = if idx == 0 { 18 } else { 14 };
        let weight = if idx == 0 { "600" } else { "400" };
        let safe = escape_xml(line);
        out.push_str(&format!(
            "<text x=\"{x:.1}\" y=\"{ly:.1}\" font-family=\"Inter,sans-serif\" font-size=\"{size}\" font-weight=\"{weight}\" fill=\"#18181b\">{safe}</text>"
        ));
    }
}

fn emu_rect(x: i64, y: i64, cx: i64, cy: i64) -> (f64, f64, f64, f64) {
    (
        x as f64 / 9525.0,
        y as f64 / 9525.0,
        cx.max(9525) as f64 / 9525.0,
        cy.max(9525) as f64 / 9525.0,
    )
}

fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if c.is_control() && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

fn canonical_image_type(mime: &str) -> Result<(&'static str, &'static str), String> {
    match mime.trim().to_ascii_lowercase().as_str() {
        "image/png" => Ok(("png", "image/png")),
        "image/jpeg" | "image/jpg" => Ok(("jpeg", "image/jpeg")),
        "image/webp" => Ok(("webp", "image/webp")),
        "image/gif" => Ok(("gif", "image/gif")),
        _ => Err("unsupported image format; use PNG, JPEG, WebP or GIF".to_owned()),
    }
}

pub fn embed_image_in_pptx(
    pptx_bytes: Vec<u8>,
    slide_number: usize,
    image_bytes: Vec<u8>,
    image_mime: &str,
    caption: Option<&str>,
) -> Result<Vec<u8>, String> {
    let (ext, safe_mime) = canonical_image_type(image_mime)?;
    let mut package = Package::open(pptx_bytes, Limits::default()).map_err(|e| e.to_string())?;
    let slide_path = format!("ppt/slides/slide{slide_number}.xml");
    if !package.contains(&slide_path) {
        return Err(format!("slide {slide_number} not found in presentation"));
    }
    let rels_path = format!("ppt/slides/_rels/slide{slide_number}.xml.rels");
    let seq = NEXT_SHAPE_SEQ.fetch_add(1, Ordering::Relaxed);
    let nonce = acloud_core::secret::random_token(6);
    let media_name = format!("ai_img_{slide_number}_{nonce}.{ext}");
    let rel_id = format!("rIdAi{nonce}");
    let shape_id = 100_000u64.saturating_add(seq);

    let slide_xml = package.read_text(&slide_path).map_err(|e| e.to_string())?;
    let updated_slide = inject_pic_xml(&slide_xml, shape_id, &rel_id, caption)?;
    package
        .set(&slide_path, updated_slide.into_bytes())
        .map_err(|e| e.to_string())?;

    let updated_rels = if package.contains(&rels_path) {
        let existing = package.read_text(&rels_path).map_err(|e| e.to_string())?;
        inject_rel_xml(&existing, &rel_id, &media_name)?
    } else {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?><Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"{rel_id}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"../media/{media_name}\"/></Relationships>"
        )
    };
    package
        .set(&rels_path, updated_rels.into_bytes())
        .map_err(|e| e.to_string())?;

    if package.contains("[Content_Types].xml") {
        let types_xml = package
            .read_text("[Content_Types].xml")
            .map_err(|e| e.to_string())?;
        let updated_types = ensure_content_type(&types_xml, ext, safe_mime);
        package
            .set("[Content_Types].xml", updated_types.into_bytes())
            .map_err(|e| e.to_string())?;
    }
    package
        .set(&format!("ppt/media/{media_name}"), image_bytes)
        .map_err(|e| e.to_string())?;
    package.write().map_err(|e| e.to_string())
}

fn inject_pic_xml(
    xml: &str,
    shape_id: u64,
    rel_id: &str,
    caption: Option<&str>,
) -> Result<String, String> {
    if !xml.contains("</p:spTree>") {
        return Err("slide XML does not contain a shape tree".to_owned());
    }
    let label = escape_xml(caption.unwrap_or("Inserted image"));
    let pic = format!(
        "<p:pic><p:nvPicPr><p:cNvPr id=\"{shape_id}\" name=\"{label}\"/><p:cNvPicPr><a:picLocks noChangeAspect=\"1\"/></p:cNvPicPr><p:nvPr/></p:nvPicPr><p:blipFill><a:blip r:embed=\"{rel_id}\"/><a:stretch><a:fillRect/></a:stretch></p:blipFill><p:spPr><a:xfrm><a:off x=\"4572000\" y=\"1371600\"/><a:ext cx=\"4114800\" cy=\"3086100\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></p:spPr></p:pic>"
    );
    Ok(xml.replacen("</p:spTree>", &format!("{pic}</p:spTree>"), 1))
}

fn inject_rel_xml(xml: &str, rel_id: &str, media_name: &str) -> Result<String, String> {
    if !xml.contains("</Relationships>") {
        return Err("slide relationships XML is malformed".to_owned());
    }
    let rel = format!(
        "<Relationship Id=\"{rel_id}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"../media/{media_name}\"/>"
    );
    Ok(xml.replacen("</Relationships>", &format!("{rel}</Relationships>"), 1))
}

fn ensure_content_type(xml: &str, ext: &str, mime: &str) -> String {
    let marker = format!("Extension=\"{ext}\"");
    if xml.contains(&marker) {
        return xml.to_owned();
    }
    let tag = format!("<Default Extension=\"{ext}\" ContentType=\"{mime}\"/>");
    xml.replacen("</Types>", &format!("{tag}</Types>"), 1)
}
