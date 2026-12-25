use crate::desk::Desk;
use crate::measures::{Area, area};
use crate::orders::{Payload, needed};
use pdfcraft_engine::{BoxSpec, Edit, FieldConflicts, LabelStyle, PageBox};
use serde::Deserialize;
use std::sync::Arc;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Numbers {
    Decimal,
    UpperRoman,
    LowerRoman,
    UpperLetter,
    LowerLetter,
    None,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum SheetOrder {
    Turn {
        pages: Vec<usize>,
        by: i64,
    },
    Remove {
        pages: Vec<usize>,
    },
    Move {
        pages: Vec<usize>,
        to: usize,
    },
    Reverse {
        pages: Vec<usize>,
    },
    Copy {
        pages: Vec<usize>,
    },
    Blank {
        at: usize,
        width: f64,
        height: f64,
    },
    Insert {
        at: usize,
        name: String,
        pages: Option<Vec<usize>>,
    },
    Swap {
        pages: Vec<usize>,
        name: String,
        from: usize,
    },
    Crop {
        pages: Vec<usize>,
        area: Option<Area>,
    },
    Number {
        from: usize,
        to: usize,
        style: Numbers,
        #[serde(default)]
        prefix: String,
        first: u32,
    },
}

fn source(desk: &Desk, name: &str, payload: Payload) -> Result<Arc<Vec<u8>>, String> {
    let (_, bytes) = desk
        .session
        .insert_source_inline(desk.doc, name, &needed(payload)?)
        .map_err(|error| crate::answers::trouble(&error))?;
    Ok(bytes)
}

impl SheetOrder {
    pub fn edit(self, desk: &Desk, payload: Payload) -> Result<Edit, String> {
        Ok(match self {
            Self::Turn { pages, by } => Edit::RotatePages { pages, degrees: by },
            Self::Remove { pages } => Edit::DeletePages { pages },
            Self::Move { pages, to } => Edit::MovePages { pages, to },
            Self::Reverse { pages } => Edit::ReversePages { pages },
            Self::Copy { pages } => Edit::DuplicatePages { pages, at: None },
            Self::Blank { at, width, height } => Edit::InsertBlankPage { at, width, height },
            Self::Insert { at, name, pages } => {
                let bytes = source(desk, &name, payload)?;
                Edit::InsertPagesFrom {
                    name,
                    bytes,
                    pages,
                    at,
                    field_conflicts: FieldConflicts::Rename,
                }
            }
            Self::Swap { pages, name, from } => {
                let bytes = source(desk, &name, payload)?;
                let held = pdfcraft_render::inspect(bytes.clone(), None)
                    .map_err(|error| pdf_pages::trouble(&error))?
                    .pages
                    .len();
                let to = from.saturating_add(pages.len());
                if to > held {
                    return Err(format!("too_short: {held}"));
                }
                Edit::ReplacePages {
                    pages,
                    name,
                    bytes,
                    src_pages: (from..to).collect(),
                }
            }
            Self::Crop { pages, area: place } => {
                let first = pages.first().copied().ok_or("no page is chosen")?;
                let spec = match place {
                    Some(place) => BoxSpec::Rect(area(desk.sheet(first)?, place)),
                    None => BoxSpec::Remove,
                };
                Edit::SetPageBox {
                    pages,
                    which: PageBox::Crop,
                    spec,
                }
            }
            Self::Number {
                from,
                to,
                style,
                prefix,
                first,
            } => Edit::NumberPages {
                from,
                to,
                style: style.into(),
                prefix,
                first,
            },
        })
    }
}

impl From<Numbers> for LabelStyle {
    fn from(style: Numbers) -> Self {
        match style {
            Numbers::Decimal => Self::Decimal,
            Numbers::UpperRoman => Self::UpperRoman,
            Numbers::LowerRoman => Self::LowerRoman,
            Numbers::UpperLetter => Self::UpperAlpha,
            Numbers::LowerLetter => Self::LowerAlpha,
            Numbers::None => Self::None,
        }
    }
}
