mod canvas;
mod images;
#[cfg(test)]
mod tests;
mod words;

use hayro_interpret::hayro_syntax::page::Page;
use hayro_interpret::hayro_syntax::{DecryptionError, LoadPdfError, Pdf};
use hayro_interpret::kurbo::{Affine, Rect};
use hayro_interpret::{Context, Device, InterpreterCache, InterpreterSettings, interpret_page};

use crate::reading::Picture;
use canvas::Canvas;
use words::Words;

const LETTERS_OF_A_TEXT: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trouble {
    Locked,
    Damaged,
    TooLarge,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sight {
    Text(String),
    Scan { text: String, share: u8 },
}

pub struct Document(Pdf);

impl Document {
    pub fn open(bytes: Vec<u8>) -> Result<Self, Trouble> {
        match Pdf::new(bytes) {
            Ok(pdf) if pdf.pages().is_empty() => Err(Trouble::Damaged),
            Ok(pdf) => Ok(Self(pdf)),
            Err(LoadPdfError::Decryption(DecryptionError::PasswordProtected)) => {
                Err(Trouble::Locked)
            }
            Err(_) => Err(Trouble::Damaged),
        }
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
        Some(if letters >= LETTERS_OF_A_TEXT || share < 10 {
            Sight::Text(text)
        } else {
            Sight::Scan { text, share }
        })
    }

    pub fn picture(&self, page: usize) -> Result<Picture, Trouble> {
        let page = self.0.pages().get(page).ok_or(Trouble::Damaged)?;
        let mut words = Words::default();
        self.show(page, 1.0, &mut words);
        let (wide, high) = size(page);
        let scale = canvas::scale(wide * high, words.density());
        let mut canvas = Canvas::new(wide * scale, high * scale).ok_or(Trouble::Damaged)?;
        self.show(page, scale, &mut canvas);
        canvas.finished()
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
