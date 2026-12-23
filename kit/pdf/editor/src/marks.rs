use crate::content::Face;
use crate::desk::Desk;
use crate::drawing::{added, together};
use crate::measures::{Area, Point, color, quad};
use crate::orders::{Payload, needed};
use pdfcraft_engine::{
    Background, Edit, FontFamily, HeaderFooter, MarkFile, MarkKind, OverlayLook, RedactPattern,
    Shape, Style, Watermark, find_pattern,
};
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Header,
    Watermark,
    Background,
}

#[derive(Deserialize)]
pub struct Place {
    page: usize,
    boxes: Vec<Area>,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum MarkOrder {
    Header {
        pages: Vec<usize>,
        texts: [String; 6],
        size: f64,
        color: String,
        first: u32,
        #[serde(default)]
        shrink: bool,
        face: Option<Face>,
        margins: Option<[f64; 4]>,
    },
    Watermark {
        pages: Vec<usize>,
        text: String,
        size: f64,
        color: String,
        opacity: f64,
        turned: f64,
        #[serde(default)]
        behind: bool,
        #[serde(default)]
        offset: Point,
    },
    WatermarkPicture {
        pages: Vec<usize>,
        name: String,
        scale: f64,
        opacity: f64,
        turned: f64,
        #[serde(default)]
        behind: bool,
        #[serde(default)]
        offset: Point,
    },
    Background {
        pages: Vec<usize>,
        color: String,
    },
    Clear {
        kind: Kind,
    },
    Cover {
        parts: Vec<Place>,
        #[serde(default)]
        label: String,
    },
    CoverPages {
        pages: Vec<usize>,
    },
    Uncover,
    Black,
}

impl MarkOrder {
    pub fn edit(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        Ok(match self {
            Self::Header {
                pages,
                texts,
                size,
                color: tint,
                first,
                shrink,
                face,
                margins,
            } => Edit::AddHeaderFooter {
                pages,
                settings: HeaderFooter {
                    text: texts,
                    font: face.map_or(FontFamily::Helvetica, Into::into),
                    font_size: size.clamp(4.0, 72.0),
                    color: color(&tint).unwrap_or([0.0; 3]),
                    start_number: first,
                    shrink,
                    margins: margins.unwrap_or(HeaderFooter::default().margins),
                    ..HeaderFooter::default()
                },
                replace: true,
            },
            Self::Watermark {
                pages,
                text,
                size,
                color: tint,
                opacity,
                turned,
                behind,
                offset,
            } => Edit::AddWatermark {
                pages,
                settings: Watermark {
                    text,
                    font_size: size,
                    color: color(&tint).unwrap_or([0.6; 3]),
                    opacity,
                    rotation: turned,
                    behind,
                    offset,
                    ..Watermark::default()
                },
                replace: true,
                file: None,
            },
            other => other.covering(desk, payload)?,
        })
    }

    fn covering(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        Ok(match self {
            Self::WatermarkPicture {
                pages,
                name,
                scale,
                opacity,
                turned,
                behind,
                offset,
            } => Edit::AddWatermark {
                pages,
                settings: Watermark {
                    scale,
                    opacity,
                    rotation: turned,
                    behind,
                    offset,
                    ..Watermark::default()
                },
                replace: true,
                file: Some(MarkFile {
                    name,
                    bytes: needed(payload)?,
                    page: 0,
                }),
            },
            Self::Background { pages, color: tint } => Edit::AddBackground {
                pages,
                settings: Background {
                    color: color(&tint).unwrap_or([1.0; 3]),
                    ..Background::default()
                },
                replace: true,
                file: None,
            },
            Self::Clear { kind } => Edit::RemoveMarks { kind: kind.into() },
            Self::Cover { parts, label } => covered(desk, parts, &label)?,
            Self::CoverPages { pages } => {
                let whole = |page: usize| -> Result<Place, String> {
                    let sheet = desk.sheet(page)?;
                    Ok(Place {
                        page,
                        boxes: vec![[0.0, 0.0, f64::from(sheet.width), f64::from(sheet.height)]],
                    })
                };
                covered(
                    desk,
                    pages.into_iter().map(whole).collect::<Result<_, _>>()?,
                    "",
                )?
            }
            Self::Uncover => Edit::ClearRedactions,
            Self::Black => Edit::ApplyRedactions { pages: None },
            _ => return Err("the order is not known".into()),
        })
    }
}

impl From<Kind> for MarkKind {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Header => Self::HeaderFooter,
            Kind::Watermark => Self::Watermark,
            Kind::Background => Self::Background,
        }
    }
}

fn covered(desk: &Desk, parts: Vec<Place>, label: &str) -> Result<Edit, String> {
    let style = Style {
        color: [0.8, 0.1, 0.1],
        fill: Some([0.0; 3]),
        ..Style::default()
    };
    let mut edits = Vec::new();
    for part in parts.into_iter().filter(|part| !part.boxes.is_empty()) {
        let sheet = desk.sheet(part.page)?;
        let quads = part.boxes.iter().map(|area| quad(sheet, *area)).collect();
        let look = OverlayLook {
            color: [1.0; 3],
            ..OverlayLook::default()
        };
        edits.push(added(
            desk,
            part.page,
            Shape::Redact {
                quads,
                overlay: label.into(),
                look,
            },
            style.clone(),
            String::new(),
        ));
    }
    together(edits, "Mark for redaction")
}

impl Desk {
    pub(crate) fn patterned(&mut self, page: usize, name: &str) -> Result<Value, String> {
        let pattern = RedactPattern::from_id(name).ok_or("no such pattern")?;
        let hits = self
            .drawer
            .find_with(page, |letters| find_pattern(pattern, letters))?;
        Ok(json!(hits))
    }
}
