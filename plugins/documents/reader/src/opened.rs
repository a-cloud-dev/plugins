use crate::office;
use crate::pdf::{Document, Photo, Place, Sight, Trouble};
use crate::pictures::File;
use crate::reading::Picture;

const HEAD: usize = 1024;

pub enum Opened {
    Pdf(Box<Document>),
    Picture(File),
    Words(Vec<String>),
}

impl Opened {
    pub fn open(bytes: Vec<u8>) -> Result<Self, Trouble> {
        let head = &bytes[..bytes.len().min(HEAD)];
        let file = match crate::format::of_content(head) {
            Some("jpg") => File::Jpeg(bytes),
            Some("png") => File::Png(bytes),
            Some("tif") => File::Tiff(bytes),
            Some("webp") => File::Webp(bytes),
            Some("office") => return office::read(bytes).map(Self::Words),
            _ => return Document::open(bytes).map(|pdf| Self::Pdf(Box::new(pdf))),
        };
        Ok(Self::Picture(file))
    }

    pub fn pages(&self) -> Result<usize, Trouble> {
        match self {
            Self::Pdf(pdf) => Ok(pdf.pages()),
            Self::Picture(file) => file.pages(),
            Self::Words(pages) => Ok(pages.len()),
        }
    }

    #[must_use]
    pub fn look(&self, page: usize) -> Option<Sight> {
        match self {
            Self::Pdf(pdf) => pdf.look(page),
            Self::Picture(file) => (page < file.pages().ok()?).then(|| Sight::Scan {
                text: String::new(),
                share: 100,
            }),
            Self::Words(pages) => pages.get(page).cloned().map(Sight::Text),
        }
    }

    pub fn picture(&self, page: usize) -> Result<Picture, Trouble> {
        match self {
            Self::Pdf(pdf) => pdf.picture(page),
            Self::Picture(file) => file.picture(page),
            Self::Words(_) => Err(Trouble::Damaged),
        }
    }

    #[must_use]
    pub fn photo(self, page: usize) -> Option<(Photo, Place)> {
        match self {
            Self::Pdf(pdf) => pdf.photo(page),
            Self::Picture(file) => file.photo(page),
            Self::Words(_) => None,
        }
    }
}
