mod bound;
pub mod canvas;
pub mod images;
mod letters;
pub mod packing;
mod photo;
#[cfg(test)]
mod tests;
mod unpacked;
mod weave;
mod words;

use hayro_interpret::hayro_syntax::page::Page;
use hayro_interpret::hayro_syntax::{DecryptionError, LoadPdfError, Pdf};
use hayro_interpret::kurbo::{Affine, Rect};
use hayro_interpret::{Context, Device, InterpreterCache, InterpreterSettings, interpret_page};
use std::cell::OnceCell;

use crate::reading::Picture;
use bound::Shares;
pub use bound::{Leaf, Losses, Shape, Sink, bound, losses};
use canvas::Canvas;
use photo::Finder;
pub use photo::{Photo, Place, Unfolding};
use words::Words;

const LETTERS_OF_A_TEXT: usize = 40;
const A_SCAN: u8 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    Locked,
    Damaged,
    TooLarge,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sight {
    Text(String),
    Both(String),
    Scan { text: String, share: u8 },
}

pub struct Document(Pdf, OnceCell<Shares>);

impl Document {
    pub fn open(bytes: Vec<u8>) -> Result<Self, Trouble> {
        Self::unlocked(bytes, "")
    }

    pub fn unlocked(bytes: Vec<u8>, password: &str) -> Result<Self, Trouble> {
        match Pdf::new_with_password(bytes, password) {
            Ok(pdf) if pdf.pages().is_empty() => Err(Trouble::Damaged),
            Ok(pdf) => Ok(Self(pdf, OnceCell::new())),
            Err(LoadPdfError::Decryption(DecryptionError::PasswordProtected)) => {
                Err(Trouble::Locked)
            }
            Err(_) => Err(Trouble::Damaged),
        }
    }

    #[must_use]
    pub fn is_guarded(&self) -> bool {
        self.holds(b"/Encrypt")
    }

    #[must_use]
    pub fn is_signed(&self) -> bool {
        self.holds(b"/ByteRange")
    }

    fn holds(&self, word: &[u8]) -> bool {
        memchr::memmem::find(self.0.data().as_ref(), word).is_some()
    }

    #[must_use]
    pub fn pages(&self) -> usize {
        self.0.pages().len()
    }

    #[must_use]
    pub fn look(&self, page: usize) -> Option<Sight> {
        let page = self.0.pages().get(page)?;
        let mut words = Words::default();
        self.show(page, 1.0, &mut words);
        let share = words.covered(size(page));
        let text = words.text();
        let letters = text.chars().filter(|one| one.is_alphanumeric()).count();
        Some(match share {
            A_SCAN.. if letters >= LETTERS_OF_A_TEXT => Sight::Both(text),
            10.. if letters < LETTERS_OF_A_TEXT => Sight::Scan { text, share },
            _ => Sight::Text(text),
        })
    }

    pub fn picture(&self, page: usize) -> Result<Picture, Trouble> {
        let page = self.0.pages().get(page).ok_or(Trouble::Damaged)?;
        let (wide, high) = size(page);
        let scale = self.scale(page);
        let mut canvas = Canvas::new(wide * scale, high * scale).ok_or(Trouble::Damaged)?;
        self.show(page, scale, &mut canvas);
        canvas.finished()
    }

    #[must_use]
    pub fn photo(&self, page: usize) -> Option<(Photo, Place)> {
        let page = self.0.pages().get(page)?;
        let (wide, high) = size(page);
        let scale = self.scale(page);
        let canvas = Canvas::new(wide * scale, high * scale)?;
        let mut finder = Finder::default();
        self.show(page, scale, &mut finder);
        let photo = finder.only()?;
        let (width, height) = canvas.size();
        let transform = photo.transform.as_coeffs();
        let packing = photo.packing.clone();
        Some((
            photo,
            Place {
                width,
                height,
                transform,
                packing,
                sheet: None,
            },
        ))
    }

    fn scale(&self, page: &Page<'_>) -> f64 {
        let mut words = Words::default();
        self.show(page, 1.0, &mut words);
        let (wide, high) = size(page);
        canvas::scale(wide * high, words.density())
    }

    fn show<'a>(&'a self, page: &'a Page<'a>, scale: f64, device: &mut impl Device<'a>) {
        let (wide, high) = size(page);
        let cache = InterpreterCache::new();
        let transform = Affine::scale(scale) * placed(page);
        let mut context = Context::new(
            transform,
            Rect::new(0.0, 0.0, wide * scale, high * scale),
            &cache,
            self.0.xref(),
            InterpreterSettings::default(),
        );
        interpret_page(page, &mut context, device);
    }
}

fn size(page: &Page<'_>) -> (f64, f64) {
    let (wide, high) = page.render_dimensions();
    (f64::from(wide), f64::from(high))
}

fn placed(page: &Page<'_>) -> Affine {
    Affine::new(page.initial_transform(true).as_coeffs())
}
