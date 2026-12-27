use crate::desk::Desk;
use crate::drawing::{added, drawn, lines, marked, replaced, stamped};
use crate::measures::{Area, Point, area, color, point};
use crate::measuring::{Extent, Gauge, measured};
use crate::orders::{Payload, Reach, needed};
use pdfcraft_engine::{AttachIcon, Edit, MarkFile, NoteIcon, Shape, Style};
use serde::Deserialize;

#[derive(Clone, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Look {
    pub(crate) color: String,
    pub(crate) fill: Option<String>,
    pub(crate) opacity: f64,
    pub(crate) width: f64,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            color: "#ffd100".into(),
            fill: None,
            opacity: 1.0,
            width: 1.0,
        }
    }
}

impl Look {
    pub(crate) fn style(&self) -> Style {
        Style {
            color: color(&self.color).unwrap_or([1.0, 0.82, 0.0]),
            fill: self.fill.as_deref().and_then(color),
            opacity: self.opacity.clamp(0.05, 1.0),
            width: self.width.clamp(0.0, 40.0),
            ..Style::default()
        }
    }
}

#[derive(Deserialize)]
pub struct Part {
    pub(crate) page: usize,
    pub(crate) boxes: Vec<Area>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Line {
    Highlight,
    Underline,
    Strike,
    Squiggly,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Figure {
    Rectangle,
    Oval,
    Line,
    Arrow,
    Polygon,
    Cloud,
    Path,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum State {
    None,
    Accepted,
    Rejected,
    Cancelled,
    Completed,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum CommentOrder {
    Mark {
        kind: Line,
        parts: Vec<Part>,
        #[serde(default)]
        text: String,
        #[serde(default)]
        look: Look,
    },
    Replace {
        page: usize,
        boxes: Vec<Area>,
        text: String,
    },
    Note {
        page: usize,
        at: Point,
        #[serde(default)]
        text: String,
        #[serde(default)]
        look: Look,
    },
    Text {
        page: usize,
        area: Area,
        text: String,
        size: f64,
        #[serde(default)]
        look: Look,
    },
    Draw {
        page: usize,
        strokes: Vec<Vec<Point>>,
        #[serde(default)]
        soft: bool,
        #[serde(default)]
        look: Look,
    },
    Shape {
        page: usize,
        figure: Figure,
        points: Vec<Point>,
        #[serde(default)]
        look: Look,
    },
    Measure {
        page: usize,
        extent: Extent,
        points: Vec<Point>,
        gauge: Gauge,
        #[serde(default)]
        look: Look,
    },
    Stamp {
        page: usize,
        area: Area,
        stamp: String,
        #[serde(default)]
        look: Look,
    },
    Picture {
        page: usize,
        area: Area,
        name: String,
    },
    Attach {
        page: usize,
        at: Point,
        name: String,
    },
    Write {
        page: usize,
        index: usize,
        text: String,
    },
    Answer {
        page: usize,
        index: usize,
        text: String,
    },
    State {
        page: usize,
        index: usize,
        state: State,
    },
    Tick {
        page: usize,
        index: usize,
        to: bool,
    },
    Lock {
        page: usize,
        index: usize,
        to: bool,
    },
    Move {
        page: usize,
        index: usize,
        by: Point,
    },
    Size {
        page: usize,
        index: usize,
        area: Area,
    },
    Look {
        page: usize,
        index: usize,
        color: Option<String>,
        opacity: Option<f64>,
        width: Option<f64>,
    },
    Erase {
        page: usize,
        index: usize,
        path: Vec<Point>,
        radius: f64,
    },
    Remove {
        page: usize,
        index: usize,
    },
}

impl CommentOrder {
    pub fn reach(&self) -> Reach {
        match self {
            Self::Mark { parts, .. } => Reach::Pages(parts.iter().map(|part| part.page).collect()),
            Self::Replace { page, .. }
            | Self::Note { page, .. }
            | Self::Text { page, .. }
            | Self::Draw { page, .. }
            | Self::Shape { page, .. }
            | Self::Measure { page, .. }
            | Self::Stamp { page, .. }
            | Self::Picture { page, .. }
            | Self::Attach { page, .. }
            | Self::Write { page, .. }
            | Self::Answer { page, .. }
            | Self::State { page, .. }
            | Self::Tick { page, .. }
            | Self::Lock { page, .. }
            | Self::Move { page, .. }
            | Self::Size { page, .. }
            | Self::Look { page, .. }
            | Self::Erase { page, .. }
            | Self::Remove { page, .. } => Reach::page(*page),
        }
    }

    pub fn edit(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        match self {
            Self::Mark {
                kind,
                parts,
                text,
                look,
            } => marked(desk, kind, &parts, &text, &look),
            Self::Replace { page, boxes, text } => replaced(desk, page, &boxes, text),
            Self::Note {
                page,
                at,
                text,
                look,
            } => {
                let at = point(desk.sheet(page)?, at);
                Ok(added(
                    desk,
                    page,
                    Shape::Note {
                        at,
                        icon: NoteIcon::Comment,
                    },
                    look.style(),
                    text,
                ))
            }
            Self::Text {
                page,
                area: place,
                text,
                size,
                look,
            } => {
                let shape = Shape::TextBox {
                    rect: area(desk.sheet(page)?, place),
                    font_size: size.clamp(4.0, 200.0),
                };
                Ok(added(desk, page, shape, look.style(), text))
            }
            other => other.sketched(desk, payload),
        }
    }

    fn sketched(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        match self {
            Self::Draw {
                page,
                strokes,
                soft,
                look,
            } => {
                let strokes = lines(desk, page, strokes)?;
                let shape = if soft {
                    Shape::FreehandHighlight { strokes }
                } else {
                    Shape::Ink { strokes }
                };
                Ok(added(desk, page, shape, look.style(), String::new()))
            }
            Self::Shape {
                page,
                figure,
                points,
                look,
            } => Ok(added(
                desk,
                page,
                drawn(desk, page, figure, &points)?,
                look.style(),
                String::new(),
            )),
            Self::Measure {
                page,
                extent,
                points,
                gauge,
                look,
            } => measured(desk, page, extent, &points, &gauge, &look),
            Self::Stamp {
                page,
                area: place,
                stamp,
                look,
            } => stamped(desk, page, place, &stamp, &look),
            other => other.placed(desk, payload),
        }
    }

    fn placed(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        match self {
            Self::Picture {
                page,
                area: place,
                name,
            } => Ok(Edit::AddCustomStamp {
                page,
                rect: area(desk.sheet(page)?, place),
                file: MarkFile {
                    name: name.clone(),
                    bytes: needed(payload)?,
                    page: 0,
                },
                name,
                author: desk.person.clone(),
                line: None,
            }),
            Self::Attach { page, at, name } => {
                let at = point(desk.sheet(page)?, at);
                let shape = Shape::Attachment {
                    at,
                    icon: AttachIcon::Paperclip,
                    file: name,
                    data: needed(payload)?.to_vec(),
                };
                Ok(added(
                    desk,
                    page,
                    shape,
                    Look::default().style(),
                    String::new(),
                ))
            }
            other => other.changed(desk),
        }
    }
}
