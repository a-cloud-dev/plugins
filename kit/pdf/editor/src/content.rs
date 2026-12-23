use crate::desk::Desk;
use crate::flow::flowing;
use crate::measures::{Area, Point, area, color, point, shown};
use crate::orders::{Payload, Reach, needed};
use pdf_pages::hex;
use pdfcraft_engine::{
    AddedContent, AddedText, ArrangeOrder, BlockStyle, Edit, FontFamily, ImageEdit, LinkAction,
    LinkStyle, LinkZoom, TextAlign,
};
use pdfcraft_render::PageInfo;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Align {
    Left,
    Center,
    Right,
    Justify,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Face {
    Sans,
    Serif,
    Mono,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Stack {
    Front,
    Back,
    Up,
    Down,
}

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Letters {
    size: Option<f64>,
    color: Option<String>,
    align: Option<Align>,
    bold: Option<bool>,
    italic: Option<bool>,
    underline: Option<bool>,
    face: Option<Face>,
    by: Option<Point>,
    width: Option<f64>,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum PictureChange {
    Place { area: Area },
    Turn { by: i32 },
    Flip { across: bool },
    Crop { area: Area },
    Uncrop,
    Opacity { to: f64 },
    Stack { to: Stack },
    Swap { name: String },
    Remove,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Goal {
    Page(usize),
    Url(String),
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum ContentOrder {
    Text {
        page: usize,
        block: usize,
        text: String,
        #[serde(default)]
        letters: Letters,
    },
    AddText {
        page: usize,
        area: Area,
        text: String,
        #[serde(default)]
        letters: Letters,
    },
    ChangeText {
        page: usize,
        index: usize,
        area: Area,
        text: String,
        #[serde(default)]
        letters: Letters,
    },
    AddPicture {
        page: usize,
        area: Option<Area>,
        name: String,
    },
    Picture {
        page: usize,
        index: usize,
        change: PictureChange,
    },
    RemoveAdded {
        page: usize,
        index: usize,
    },
    AddLink {
        page: usize,
        area: Area,
        to: Goal,
    },
    ChangeLink {
        page: usize,
        index: usize,
        area: Option<Area>,
        to: Option<Goal>,
    },
    RemoveLink {
        page: usize,
        index: usize,
    },
}

impl ContentOrder {
    pub fn reach(&self) -> Reach {
        match self {
            Self::Text { page, .. }
            | Self::AddText { page, .. }
            | Self::ChangeText { page, .. }
            | Self::AddPicture { page, .. }
            | Self::Picture { page, .. }
            | Self::RemoveAdded { page, .. }
            | Self::AddLink { page, .. }
            | Self::ChangeLink { page, .. }
            | Self::RemoveLink { page, .. } => Reach::page(*page),
        }
    }

    pub fn edit(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        Ok(match self {
            Self::Text {
                page,
                block,
                text,
                letters,
            } => Edit::EditTextBlock {
                page,
                block,
                text,
                style: desk.shaped(page, block, letters.block(desk.sheet(page)?))?,
            },
            Self::AddText {
                page,
                area,
                text,
                letters,
            } => Edit::AddText {
                page,
                text: letters.added(displayed(desk.sheet(page)?, area), text),
            },
            Self::ChangeText {
                page,
                index,
                area,
                text,
                letters,
            } => {
                let text = letters.added(displayed(desk.sheet(page)?, area), text);
                Edit::UpdateContent {
                    page,
                    index,
                    content: AddedContent::Text(text),
                }
            }
            Self::AddPicture { page, area, name } => {
                let sheet = desk.sheet(page)?;
                Edit::AddImage {
                    page,
                    rect: area.map(|area| displayed(sheet, area)),
                    name,
                    bytes: needed(payload)?,
                }
            }
            other => other.linked(desk, payload)?,
        })
    }

    fn linked(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        Ok(match self {
            Self::Picture {
                page,
                index,
                change,
            } => Edit::EditPageImage {
                page,
                index,
                change: change.edit(desk.sheet(page)?, payload)?,
            },
            Self::RemoveAdded { page, index } => Edit::DeleteContent { page, index },
            Self::AddLink {
                page,
                area: place,
                to,
            } => Edit::AddLink {
                page,
                rect: area(desk.sheet(page)?, place),
                action: to.into(),
                style: LinkStyle {
                    visible: false,
                    ..LinkStyle::default()
                },
            },
            Self::ChangeLink {
                page,
                index,
                area: place,
                to,
            } => {
                let sheet = desk.sheet(page)?;
                Edit::SetLink {
                    page,
                    index,
                    rect: place.map(|place| area(sheet, place)),
                    action: to.map(Into::into),
                    style: None,
                }
            }
            Self::RemoveLink { page, index } => Edit::DeleteLink { page, index },
            _ => return Err("the order is not known".into()),
        })
    }
}

fn displayed(sheet: &PageInfo, area: Area) -> [f64; 4] {
    let tall = f64::from(sheet.height);
    [
        area[0],
        tall - area[1] - area[3],
        area[0] + area[2],
        tall - area[1],
    ]
}

impl Letters {
    fn block(self, sheet: &PageInfo) -> BlockStyle {
        let offset = self.by.map(|by| {
            let (from, to) = (point(sheet, [0.0, 0.0]), point(sheet, by));
            [to[0] - from[0], to[1] - from[1]]
        });
        BlockStyle {
            size: self.size,
            color: self.color.as_deref().and_then(color),
            align: self.align.map(Into::into),
            bold: self.bold,
            underline: self.underline,
            family: self.face.map(|face| {
                (
                    face.into(),
                    self.bold.unwrap_or(false),
                    self.italic.unwrap_or(false),
                )
            }),
            width: self.width,
            offset,
            ..BlockStyle::default()
        }
    }

    fn added(self, rect: [f64; 4], text: String) -> AddedText {
        AddedText {
            rect,
            text,
            size: self.size.unwrap_or(12.0),
            color: self.color.as_deref().and_then(color).unwrap_or([0.0; 3]),
            align: self.align.map_or(TextAlign::Left, Into::into),
            bold: self.bold.unwrap_or(false),
            italic: self.italic.unwrap_or(false),
            family: self.face.map_or(FontFamily::Helvetica, Into::into),
            ..AddedText::default()
        }
    }
}

impl PictureChange {
    fn edit(self, sheet: &PageInfo, payload: Payload) -> Result<ImageEdit, String> {
        Ok(match self {
            Self::Place { area: place } => ImageEdit::Move(area(sheet, place)),
            Self::Turn { by } => ImageEdit::Rotate(by / 90),
            Self::Flip { across } => ImageEdit::Flip { horizontal: across },
            Self::Crop { area: place } => ImageEdit::Crop(area(sheet, place)),
            Self::Uncrop => ImageEdit::RemoveCrop,
            Self::Opacity { to } => ImageEdit::Opacity(to.clamp(0.0, 1.0)),
            Self::Stack { to } => ImageEdit::Arrange(to.into()),
            Self::Swap { name } => ImageEdit::Replace {
                name,
                bytes: needed(payload)?,
            },
            Self::Remove => ImageEdit::Delete,
        })
    }
}

impl From<Goal> for LinkAction {
    fn from(goal: Goal) -> Self {
        match goal {
            Goal::Page(page) => Self::Page {
                page,
                zoom: LinkZoom::Inherit,
            },
            Goal::Url(address) => Self::Uri(address),
        }
    }
}

impl From<Align> for TextAlign {
    fn from(align: Align) -> Self {
        match align {
            Align::Left => Self::Left,
            Align::Center => Self::Center,
            Align::Right => Self::Right,
            Align::Justify => Self::Justify,
        }
    }
}

impl From<Face> for FontFamily {
    fn from(face: Face) -> Self {
        match face {
            Face::Sans => Self::Helvetica,
            Face::Serif => Self::Times,
            Face::Mono => Self::Courier,
        }
    }
}

impl From<Stack> for ArrangeOrder {
    fn from(stack: Stack) -> Self {
        match stack {
            Stack::Front => Self::BringToFront,
            Stack::Back => Self::SendToBack,
            Stack::Up => Self::BringForward,
            Stack::Down => Self::SendBackward,
        }
    }
}

impl Desk {
    pub(crate) fn content(&self, page: usize) -> Result<Value, String> {
        let sheet = self.sheet(page)?;
        let document = self.document()?;
        let lines = document.text_lines(page);
        let blocks: Vec<Value> = document
            .text_blocks(page)
            .iter()
            .enumerate()
            .map(|(at, block)| {
                json!({
                    "block": at,
                    "text": flowing(block, &lines),
                    "lines": block.editor_text,
                    "box": shown(sheet, block.rect),
                    "font": pdfcraft_engine::strip_subset_tag(&block.base_font),
                    "size": block.size,
                    "bold": block.bold,
                    "italic": block.italic,
                    "color": hex(block.color.map(|part| part as f32)),
                    "turned": block.rotation,
                    "fixed": block.clips,
                })
            })
            .collect();
        let pictures: Vec<Value> = document
            .page_images(page)
            .iter()
            .enumerate()
            .map(|(at, picture)| {
                json!({ "index": at, "box": shown(sheet, picture.visible_rect.unwrap_or(picture.rect)), "group": picture.is_form })
            })
            .collect();
        Ok(json!({ "blocks": blocks, "pictures": pictures }))
    }
}
