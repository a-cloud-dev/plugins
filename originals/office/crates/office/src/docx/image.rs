use serde_json::json;

use super::ctx::Ctx;
use super::nodes::{attr_f64, attr_str, attrs_of, with_attrs};
use crate::error::{OfficeError, Result};
use crate::model::DocNode;
use crate::rels::resolve_target;
use crate::xml::{Element, parse_xml};

pub const EMU_PER_POINT: f64 = 12700.0;
pub const RASTER: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];

pub fn extension(part: &str) -> String {
    part.rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

pub fn mime_of(part: &str) -> &'static str {
    match extension(part).as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "tif" | "tiff" => "image/tiff",
        _ => "application/octet-stream",
    }
}

fn find<'a>(element: &'a Element, names: &[&str]) -> Option<&'a Element> {
    let mut current = element;
    for name in names {
        current = current.child(name)?;
    }
    Some(current)
}

pub fn simple_image(drawing: &Element, ctx: &Ctx) -> Option<DocNode> {
    let inline = drawing
        .child("inline")
        .or_else(|| drawing.child("anchor"))?;
    let (wrap, margin) = super::wrap::read_layout(inline)?;
    let extent = inline.child("extent")?;
    let cx: f64 = extent.attr("cx")?.parse().ok()?;
    let cy: f64 = extent.attr("cy")?.parse().ok()?;
    let blip = find(
        inline,
        &["graphic", "graphicData", "pic", "blipFill", "blip"],
    )?;
    let rel = ctx.rels.find(blip.attr("embed")?)?;
    if rel.external {
        return None;
    }
    let part = resolve_target(&ctx.part, &rel.target);
    if !RASTER.contains(&extension(&part).as_str()) {
        return None;
    }
    let alt = inline
        .child("docPr")
        .and_then(|d| d.attr("descr"))
        .unwrap_or_default();
    let attrs = attrs_of(&[
        ("src", json!(format!("media:{part}"))),
        ("alt", json!(alt)),
        ("width", json!(cx / EMU_PER_POINT)),
        ("height", json!(cy / EMU_PER_POINT)),
        ("part", json!(part)),
        ("wrap", json!(wrap)),
        ("margin", margin),
    ]);
    Some(with_attrs("image", attrs))
}

fn patch_size(element: &mut Element, cx: i64, cy: i64) {
    match element.local_name() {
        "extent" | "ext" if element.attr("cx").is_some() => {
            element.set_attr("cx", &cx.to_string());
            element.set_attr("cy", &cy.to_string());
        }
        _ => {}
    }
    for node in &mut element.children {
        if let crate::xml::Node::Element(child) = node {
            patch_size(child, cx, cy);
        }
    }
}

fn patch_alt(element: &mut Element, alt: &str) {
    if element.local_name() == "docPr" {
        element.set_attr("descr", alt);
    }
    for node in &mut element.children {
        if let crate::xml::Node::Element(child) = node {
            patch_alt(child, alt);
        }
    }
}

pub fn emit_existing(
    node: &DocNode,
    original: &str,
    base: Option<&DocNode>,
    ctx: &Ctx,
) -> Result<Element> {
    let mut run = parse_xml(original, &ctx.limits)?;
    let changed = |key: &str| base.is_none_or(|b| attr_f64(b, key) != attr_f64(node, key));
    if changed("width") || changed("height") {
        let cx = (attr_f64(node, "width").unwrap_or(1.0) * EMU_PER_POINT).round() as i64;
        let cy = (attr_f64(node, "height").unwrap_or(1.0) * EMU_PER_POINT).round() as i64;
        patch_size(&mut run, cx, cy);
    }
    if base.is_none_or(|b| attr_str(b, "alt") != attr_str(node, "alt")) {
        patch_alt(&mut run, attr_str(node, "alt").unwrap_or_default());
    }
    let layout_changed = base.is_none_or(|b| {
        super::nodes::attr(b, "wrap") != super::nodes::attr(node, "wrap")
            || super::nodes::attr(b, "margin") != super::nodes::attr(node, "margin")
    });
    if layout_changed && let Some(wrap) = attr_str(node, "wrap") {
        super::wrap::apply_layout(&mut run, wrap, super::nodes::attr(node, "margin"));
    }
    Ok(run)
}

pub fn decode_data_uri(source: &str) -> Result<(String, Vec<u8>)> {
    use base64::Engine;
    let rest = source
        .strip_prefix("data:")
        .ok_or_else(|| OfficeError::Model("image source".into()))?;
    let (head, data) = rest
        .split_once(',')
        .ok_or_else(|| OfficeError::Model("image data".into()))?;
    let mime = head.split(';').next().unwrap_or_default();
    let extension = match mime {
        "image/png" => "png",
        "image/jpeg" => "jpeg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/bmp" => "bmp",
        other => return Err(OfficeError::Model(format!("image type {other}"))),
    };
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data)
        .map_err(|error| OfficeError::Model(error.to_string()))?;
    Ok((extension.to_owned(), bytes))
}

pub fn emit_new(node: &DocNode, ctx: &mut Ctx) -> Result<Element> {
    let source = attr_str(node, "src").unwrap_or_default();
    let (part, id) = if let Some(existing) = source.strip_prefix("media:") {
        let target = existing
            .strip_prefix("word/")
            .unwrap_or(existing)
            .to_owned();
        (
            existing.to_owned(),
            ctx.rels.internal_id(IMAGE_REL, &target),
        )
    } else {
        let (extension, bytes) = decode_data_uri(source)?;
        let name = format!("word/media/acloud{}.{extension}", ctx.new_media.len() + 1);
        ctx.new_media.push(super::ctx::NewMedia {
            part: name.clone(),
            bytes,
        });
        let target = name.strip_prefix("word/").unwrap_or(&name).to_owned();
        (name, ctx.rels.internal_id(IMAGE_REL, &target))
    };
    let cx = (attr_f64(node, "width").unwrap_or(100.0) * EMU_PER_POINT).round() as i64;
    let cy = (attr_f64(node, "height").unwrap_or(100.0) * EMU_PER_POINT).round() as i64;
    let alt = attr_str(node, "alt").unwrap_or_default();
    let number = ctx.new_media.len() + 1;
    let xml = drawing_xml(&id, cx, cy, alt, number, &part);
    let mut run = parse_xml(&xml, &ctx.limits)?;
    if let Some(wrap) = attr_str(node, "wrap").filter(|w| *w != "inline") {
        super::wrap::apply_layout(&mut run, wrap, super::nodes::attr(node, "margin"));
    } else if let Some(margin) = super::nodes::attr(node, "margin") {
        super::wrap::apply_layout(&mut run, "inline", Some(margin));
    }
    Ok(run)
}

const IMAGE_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";

fn drawing_xml(id: &str, cx: i64, cy: i64, alt: &str, number: usize, part: &str) -> String {
    let mut escaped = String::new();
    crate::xml::escape_attr(alt, &mut escaped);
    let name = part.rsplit('/').next().unwrap_or("image");
    format!(
        "<w:r xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\"><wp:extent cx=\"{cx}\" cy=\"{cy}\"/><wp:docPr id=\"{number}\" name=\"{name}\" descr=\"{escaped}\"/><a:graphic><a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\"><pic:pic><pic:nvPicPr><pic:cNvPr id=\"{number}\" name=\"{name}\"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed=\"{id}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"
    )
}
