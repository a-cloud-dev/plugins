use std::str::FromStr;

use acloud::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Document,
    Sheet,
    Slides,
}

const FORMATS: &[(&str, Kind)] = &[
    ("docx", Kind::Document),
    ("docm", Kind::Document),
    ("dotx", Kind::Document),
    ("odt", Kind::Document),
    ("rtf", Kind::Document),
    ("txt", Kind::Document),
    ("md", Kind::Document),
    ("xlsx", Kind::Sheet),
    ("xlsm", Kind::Sheet),
    ("ods", Kind::Sheet),
    ("csv", Kind::Sheet),
    ("tsv", Kind::Sheet),
    ("pptx", Kind::Slides),
    ("pptm", Kind::Slides),
    ("odp", Kind::Slides),
];

impl Kind {
    pub fn of(name: &str) -> Option<Self> {
        let (_, extension) = name.rsplit_once('.')?;
        let extension = extension.to_ascii_lowercase();
        FORMATS
            .iter()
            .find(|(known, _)| *known == extension)
            .map(|(_, kind)| *kind)
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Document => "document",
            Self::Sheet => "sheet",
            Self::Slides => "slides",
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Document => "docx",
            Self::Sheet => "xlsx",
            Self::Slides => "pptx",
        }
    }

    pub const fn media_type(self) -> &'static str {
        match self {
            Self::Document => {
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            }
            Self::Sheet => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Slides => {
                "application/vnd.openxmlformats-officedocument.presentationml.presentation"
            }
        }
    }

    pub const fn untitled(self, german: bool) -> &'static str {
        match (self, german) {
            (Self::Document, false) => "Document",
            (Self::Document, true) => "Dokument",
            (Self::Sheet, false) => "Workbook",
            (Self::Sheet, true) => "Mappe",
            (Self::Slides, false) => "Presentation",
            (Self::Slides, true) => "Präsentation",
        }
    }
}

impl FromStr for Kind {
    type Err = Error;

    fn from_str(text: &str) -> Result<Self> {
        [Self::Document, Self::Sheet, Self::Slides]
            .into_iter()
            .find(|kind| kind.key() == text)
            .ok_or_else(|| Error::invalid("there is no such kind of file"))
    }
}
