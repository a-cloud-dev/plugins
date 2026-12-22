use crate::{Editor, EditorError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Document,
    Presentation,
    Spreadsheet,
    Pdf,
}

impl Kind {
    pub fn parse(tag: &str) -> Option<Kind> {
        match tag {
            "document" => Some(Kind::Document),
            "presentation" => Some(Kind::Presentation),
            "spreadsheet" => Some(Kind::Spreadsheet),
            "pdf" => Some(Kind::Pdf),
            _ => None,
        }
    }
}

#[cfg(not(all(
    feature = "document",
    feature = "presentation",
    feature = "spreadsheet",
    feature = "pdf"
)))]
fn unavailable(kind: Kind) -> Result<Box<dyn Editor>, EditorError> {
    Err(EditorError::Unsupported(format!(
        "{kind:?} is not built into this editor"
    )))
}

pub fn open(kind: Kind, name: &str, bytes: &[u8]) -> Result<Box<dyn Editor>, EditorError> {
    match kind {
        #[cfg(feature = "document")]
        Kind::Document => Ok(Box::new(crate::DocumentEditor::open(name, bytes)?)),
        #[cfg(feature = "presentation")]
        Kind::Presentation => Ok(Box::new(crate::PresentationEditor::open(name, bytes)?)),
        #[cfg(feature = "spreadsheet")]
        Kind::Spreadsheet => Ok(Box::new(crate::SpreadsheetEditor::open(name, bytes)?)),
        #[cfg(feature = "pdf")]
        Kind::Pdf => Ok(Box::new(crate::PdfEditor::open(name, bytes)?)),
        #[cfg(not(feature = "document"))]
        Kind::Document => unavailable(kind),
        #[cfg(not(feature = "presentation"))]
        Kind::Presentation => unavailable(kind),
        #[cfg(not(feature = "spreadsheet"))]
        Kind::Spreadsheet => unavailable(kind),
        #[cfg(not(feature = "pdf"))]
        Kind::Pdf => unavailable(kind),
    }
}
