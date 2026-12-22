use std::collections::BTreeMap;

use crate::docx::Opaques;
use crate::model::Fill;
use crate::rels::{Rels, resolve_target};
use crate::xml::{Element, to_xml};

#[derive(Clone, Debug, Default)]
pub struct Theme {
    pub colors: BTreeMap<String, String>,
    pub major_font: String,
    pub minor_font: String,
}

impl Theme {
    pub fn read(root: Option<&Element>) -> Self {
        let elements = root.and_then(|r| r.child("themeElements"));
        let mut colors = BTreeMap::new();
        let scheme = elements.and_then(|t| t.child("clrScheme"));
        for color in scheme.into_iter().flat_map(Element::elements) {
            let value = color.elements().next().and_then(|c| {
                c.attr("val")
                    .filter(|_| c.local_name() == "srgbClr")
                    .or_else(|| c.attr("lastClr"))
            });
            if let Some(value) = value {
                colors.insert(
                    color.local_name().to_owned(),
                    format!("#{}", value.to_ascii_uppercase()),
                );
            }
        }
        let fonts = elements.and_then(|t| t.child("fontScheme"));
        let font = |name: &str| {
            fonts
                .and_then(|f| f.child(name))
                .and_then(|f| f.child("latin"))
                .and_then(|l| l.attr("typeface"))
                .unwrap_or_default()
                .to_owned()
        };
        Self {
            colors,
            major_font: font("majorFont"),
            minor_font: font("minorFont"),
        }
    }

    fn alias(&self, name: &str) -> Option<&String> {
        let mapped = match name {
            "bg1" => "lt1",
            "tx1" => "dk1",
            "bg2" => "lt2",
            "tx2" => "dk2",
            other => other,
        };
        self.colors.get(mapped)
    }

    pub fn color_of(&self, container: &Element) -> Option<(String, Option<String>)> {
        let color = container.elements().next()?;
        match color.local_name() {
            "srgbClr" => Some((
                format!("#{}", color.attr("val")?.to_ascii_uppercase()),
                None,
            )),
            "schemeClr" => {
                let name = color.attr("val")?;
                Some((self.alias(name)?.clone(), Some(name.to_owned())))
            }
            "sysClr" => Some((
                format!(
                    "#{}",
                    color
                        .attr("lastClr")
                        .unwrap_or("000000")
                        .to_ascii_uppercase()
                ),
                None,
            )),
            "prstClr" => Some(("#000000".to_owned(), None)),
            _ => None,
        }
    }

    fn first_color(&self, fill: &Element) -> Option<String> {
        let holder = match fill.local_name() {
            "gradFill" => fill.child("gsLst")?.elements().next()?,
            "pattFill" => fill.child("fgClr")?,
            _ => return None,
        };
        self.color_of(holder).map(|(color, _)| color)
    }

    pub fn fill_of(
        &self,
        properties: &Element,
        opaques: &mut Opaques,
        media: Option<(&Rels, &str)>,
    ) -> Option<Fill> {
        for child in properties.elements() {
            match child.local_name() {
                "noFill" => return Some(Fill::None),
                "solidFill" => {
                    let (color, theme) = self.color_of(child)?;
                    return Some(Fill::Solid { color, theme });
                }
                "gradFill" | "blipFill" | "pattFill" | "grpFill" => {
                    return Some(Fill::Opaque {
                        label: child.local_name().to_owned(),
                        reference: opaques.add(to_xml(child)),
                        color: self.first_color(child),
                        src: picture_source(child, media),
                    });
                }
                _ => {}
            }
        }
        None
    }
}

const RASTER: [&str; 6] = ["png", "jpg", "jpeg", "gif", "webp", "bmp"];

fn picture_source(fill: &Element, media: Option<(&Rels, &str)>) -> Option<String> {
    let (rels, part) = media?;
    let rel = rels.find(fill.child("blip")?.attr("embed")?)?;
    if rel.external {
        return None;
    }
    let target = resolve_target(part, &rel.target);
    let extension = target.rsplit('.').next()?.to_ascii_lowercase();
    RASTER
        .contains(&extension.as_str())
        .then(|| format!("media:{target}"))
}
