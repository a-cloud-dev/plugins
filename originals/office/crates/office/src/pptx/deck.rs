use super::color::Theme;
use super::shapes::ShapeReader;
use super::text::read_body;
use super::text_styles;
use crate::docx::Opaques;
use crate::error::{OfficeError, Result};
use crate::limits::Limits;
use crate::model::{
    Fill, PlaceholderBox, PresentationModel, Shape, Slide, SlideLayout, SlideSize, TextBody,
    ThemeInfo,
};
use crate::package::Package;
use crate::rels::{Rels, main_part, resolve_target};
use crate::xml::{Element, parse_xml};

pub struct Deck {
    pub part: String,
    pub model: PresentationModel,
}

pub fn layout_id(part: &str) -> String {
    part.rsplit('/')
        .next()
        .unwrap_or(part)
        .trim_end_matches(".xml")
        .to_owned()
}

fn read_xml(package: &mut Package, part: &str, limits: &Limits) -> Result<Element> {
    parse_xml(&package.read_text(part)?, limits)
}

pub fn analyze(package: &mut Package, limits: &Limits) -> Result<Deck> {
    let part = main_part(package, limits)?;
    let rels = Rels::read(package, &part, limits)?;
    let xml = package.read_text(&part)?;
    let root = parse_xml(&xml, limits)?;
    let master_parts: Vec<String> = rels
        .items
        .iter()
        .filter(|rel| rel.kind_is("slideMaster"))
        .map(|rel| resolve_target(&part, &rel.target))
        .collect();
    let theme_part = master_parts
        .first()
        .map(|master| master_theme(package, master, limits))
        .transpose()?
        .flatten();
    let theme_root = theme_part
        .map(|p| read_xml(package, &p, limits))
        .transpose()?;
    let theme = Theme::read(theme_root.as_ref());
    let mut opaques = Opaques::default();
    let layouts = read_layouts(package, &master_parts, &theme, &mut opaques, limits)?;
    let slides = read_slides(package, &root, &rels, &part, &theme, &mut opaques, limits)?;
    let model = PresentationModel {
        size: slide_size(&root),
        slides,
        layouts: layouts.clone(),
        theme: ThemeInfo {
            colors: theme.colors.clone(),
            major_font: theme.major_font.clone(),
            minor_font: theme.minor_font.clone(),
            text_styles: master_parts
                .first()
                .and_then(|master| read_xml(package, master, limits).ok())
                .map(|root| text_styles::master_styles(&root))
                .unwrap_or_default(),
        },
    };
    Ok(Deck { part, model })
}

fn read_slides(
    package: &mut Package,
    root: &Element,
    rels: &Rels,
    part: &str,
    theme: &Theme,
    opaques: &mut Opaques,
    limits: &Limits,
) -> Result<Vec<Slide>> {
    let mut slides = Vec::new();
    let ids = root
        .child("sldIdLst")
        .map(|l| l.elements().collect::<Vec<_>>())
        .unwrap_or_default();
    for entry in ids {
        let number = entry
            .attrs
            .iter()
            .find(|(k, _)| k == "id")
            .and_then(|(_, v)| v.parse::<u32>().ok());
        let rel_key = entry
            .attrs
            .iter()
            .find(|(k, _)| k.ends_with(":id"))
            .map(|(_, v)| v.clone());
        let (Some(sld_id), Some(rel_key)) = (number, rel_key) else {
            continue;
        };
        let rel = rels
            .find(&rel_key)
            .ok_or_else(|| OfficeError::Package("slide relationship".into()))?;
        let slide_part = resolve_target(part, &rel.target);
        slides.push(read_slide(
            package,
            &slide_part,
            sld_id,
            theme,
            opaques,
            limits,
        )?);
    }
    Ok(slides)
}

fn slide_size(root: &Element) -> SlideSize {
    let size = root.child("sldSz");
    let get = |key: &str, fallback: i64| {
        size.and_then(|s| s.attr(key))
            .and_then(|v| v.parse().ok())
            .unwrap_or(fallback)
    };
    SlideSize {
        cx: get("cx", 9_144_000),
        cy: get("cy", 6_858_000),
    }
}

fn master_theme(package: &mut Package, master: &str, limits: &Limits) -> Result<Option<String>> {
    let rels = Rels::read(package, master, limits)?;
    Ok(rels
        .first_of("theme")
        .map(|rel| resolve_target(master, &rel.target))
        .filter(|name| package.contains(name)))
}

fn read_layouts(
    package: &mut Package,
    masters: &[String],
    theme: &Theme,
    opaques: &mut Opaques,
    limits: &Limits,
) -> Result<Vec<SlideLayout>> {
    let mut layouts = Vec::new();
    for master in masters {
        let rels = Rels::read(package, master, limits)?;
        let master_root = read_xml(package, master, limits)?;
        let master_shapes = decor_and_boxes(&master_root, &rels, master, theme, opaques);
        let layout_rels: Vec<String> = Rels::read(package, master, limits)?
            .items
            .iter()
            .filter(|rel| rel.kind_is("slideLayout"))
            .map(|rel| resolve_target(master, &rel.target))
            .collect();
        for layout in layout_rels {
            if !package.contains(&layout) {
                continue;
            }
            let root = read_xml(package, &layout, limits)?;
            let rels = Rels::read(package, &layout, limits)?;
            let (decor, mut boxes) = decor_and_boxes(&root, &rels, &layout, theme, opaques);
            let levels = text_styles::placeholder_levels(&root);
            for placeholder in &mut boxes {
                placeholder.level = levels
                    .get(&(placeholder.kind.clone(), placeholder.idx))
                    .cloned();
            }
            let inherited = master_shapes.0.clone();
            let placeholders = fill_boxes(boxes, &master_shapes.1);
            let id = layout_id(&layout);
            layouts.push(SlideLayout {
                id,
                name: root
                    .child("cSld")
                    .and_then(|c| c.attr("name"))
                    .unwrap_or_default()
                    .to_owned(),
                background: background_of(&root, theme, opaques, (&rels, &layout)),
                placeholders,
                decor: inherited.into_iter().chain(decor).collect(),
            });
        }
    }
    Ok(layouts)
}

fn decor_and_boxes(
    root: &Element,
    rels: &Rels,
    part: &str,
    theme: &Theme,
    opaques: &mut Opaques,
) -> (Vec<Shape>, Vec<PlaceholderBox>) {
    let Some(tree) = root.child("cSld").and_then(|c| c.child("spTree")) else {
        return (Vec::new(), Vec::new());
    };
    let mut reader = ShapeReader::new(theme, rels, part, opaques);
    let shapes = reader.read_all(tree);
    let mut decor = Vec::new();
    let mut boxes = Vec::new();
    for shape in shapes {
        match shape {
            Shape::Text {
                placeholder: Some(ph),
                base,
                text,
                ..
            } => boxes.push(PlaceholderBox {
                kind: ph.kind,
                idx: ph.idx,
                geometry: base.geometry,
                prompt: text_of(&text),
                level: None,
            }),
            other => decor.push(other),
        }
    }
    (decor, boxes)
}

fn text_of(body: &TextBody) -> Option<String> {
    let text: String = body
        .paragraphs
        .iter()
        .flat_map(|p| &p.runs)
        .filter_map(|run| match run {
            crate::model::SlideRun::Text { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    (!text.is_empty()).then_some(text)
}

fn fill_boxes(mut boxes: Vec<PlaceholderBox>, inherited: &[PlaceholderBox]) -> Vec<PlaceholderBox> {
    for placeholder in &mut boxes {
        if placeholder.geometry.is_none() {
            placeholder.geometry = inherited
                .iter()
                .find(|m| m.kind == placeholder.kind && m.geometry.is_some())
                .and_then(|m| m.geometry.clone());
        }
    }
    boxes
}

fn background_of(
    root: &Element,
    theme: &Theme,
    opaques: &mut Opaques,
    media: (&Rels, &str),
) -> Option<Fill> {
    let properties = root.child("cSld")?.child("bg")?.child("bgPr")?;
    theme.fill_of(properties, opaques, Some(media))
}

fn read_slide(
    package: &mut Package,
    part: &str,
    sld_id: u32,
    theme: &Theme,
    opaques: &mut Opaques,
    limits: &Limits,
) -> Result<Slide> {
    let xml = package.read_text(part)?;
    let root = parse_xml(&xml, limits)?;
    let rels = Rels::read(package, part, limits)?;
    let tree = root
        .child("cSld")
        .and_then(|c| c.child("spTree"))
        .ok_or_else(|| OfficeError::Missing("shape tree".into()))?;
    let shapes = ShapeReader::new(theme, &rels, part, opaques).read_all(tree);
    let layout = rels
        .first_of("slideLayout")
        .map(|rel| layout_id(&resolve_target(part, &rel.target)))
        .unwrap_or_default();
    let notes_part = rels
        .first_of("notesSlide")
        .map(|rel| resolve_target(part, &rel.target));
    let notes = match &notes_part {
        Some(name) if package.contains(name) => read_notes(package, name, theme, limits)?,
        _ => None,
    };
    let model = Slide {
        id: format!("sl{sld_id}"),
        layout_id: layout,
        hidden: root.attr("show") == Some("0"),
        has_transition: xml.contains(":transition"),
        background: background_of(&root, theme, opaques, (&rels, part)),
        shapes,
        notes,
    };
    Ok(model)
}

fn read_notes(
    package: &mut Package,
    part: &str,
    theme: &Theme,
    limits: &Limits,
) -> Result<Option<TextBody>> {
    let root = read_xml(package, part, limits)?;
    let rels = Rels::read(package, part, limits)?;
    let Some(tree) = root.child("cSld").and_then(|c| c.child("spTree")) else {
        return Ok(None);
    };
    let links = |id: &str| {
        rels.find(id)
            .filter(|r| r.external)
            .map(|r| r.target.clone())
    };
    if let Some(at) = super::notes::notes_index(tree)
        && let Some(crate::xml::Node::Element(shape)) = tree.children.get(at)
        && let Some(body) = shape.child("txBody")
    {
        return Ok(Some(read_body(body, theme, &links)));
    }
    Ok(None)
}
