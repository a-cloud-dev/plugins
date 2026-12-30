mod jpeg;
mod png;
#[cfg(test)]
mod tests;
pub mod tiff;
mod turned;
mod webp;

use hayro_interpret::kurbo::Affine;

use crate::pdf::canvas::Canvas;
use crate::pdf::images::{Grey, Shown};
use crate::pdf::packing::Packing;
use crate::pdf::{Photo, Place, Trouble, Unfolding};
use crate::reading::Picture;
use turned::turned;

const LARGEST: f64 = 3_900_000.0;
const CLOSEST: f64 = 2.0;
const MOST_AT_ONCE: usize = 3_000_000;
const MOST_BYTES: usize = 16 * 1024 * 1024;

struct Look {
    width: usize,
    height: usize,
    turn: u16,
}

struct Spread {
    canvas: Canvas,
    transform: Affine,
}

impl Look {
    fn spread(&self) -> Option<Spread> {
        let (wide, high) = (self.width as f64, self.height as f64);
        let scale = (LARGEST / (wide * high).max(1.0)).sqrt().min(CLOSEST);
        let is_lying = (5..=8).contains(&self.turn);
        let (across, down) = if is_lying { (high, wide) } else { (wide, high) };
        Some(Spread {
            canvas: Canvas::new(across * scale, down * scale)?,
            transform: Affine::scale(scale) * turned(self.turn, (wide, high)),
        })
    }

    fn placed(&self, bytes: Vec<u8>, packing: Option<Packing>) -> Option<(Photo, Place)> {
        if bytes.len() > MOST_BYTES {
            return None;
        }
        let Spread { canvas, transform } = self.spread()?;
        let (width, height) = canvas.size();
        let place = Place {
            width,
            height,
            transform: transform.as_coeffs(),
            packing: packing.clone(),
            sheet: None,
        };
        let photo = Photo {
            bytes,
            transform,
            packing,
        };
        Some((photo, place))
    }
}

struct Drawn {
    grey: Grey,
    turn: u16,
}

impl Drawn {
    fn finished(self) -> Result<Picture, Trouble> {
        let look = Look {
            width: self.grey.width,
            height: self.grey.height,
            turn: self.turn,
        };
        let mut spread = look.spread().ok_or(Trouble::Damaged)?;
        let shown = Shown {
            grey: self.grey,
            mask: None,
        };
        spread.canvas.paint(&shown, spread.transform);
        spread.canvas.finished()
    }
}

fn sheet(bytes: &[u8], page: usize) -> Option<(tiff::Bands<'_>, Look)> {
    let mut bands = tiff::Bands::new(bytes, page)?;
    let look = Look {
        width: bands.width,
        height: bands.height,
        turn: bands.turn(),
    };
    Some((bands, look))
}

fn at_once(bytes: &[u8], page: usize) -> Result<Picture, Trouble> {
    let (mut bands, look) = sheet(bytes, page).ok_or(Trouble::Damaged)?;
    if !bands.is_light() {
        return Err(Trouble::TooLarge);
    }
    let Spread { canvas, transform } = look.spread().ok_or(Trouble::Damaged)?;
    let (width, height) = canvas.size();
    let place = Place {
        width,
        height,
        transform: transform.as_coeffs(),
        packing: None,
        sheet: Some(page),
    };
    let mut unfolding = Unfolding::new(bytes, place).ok_or(Trouble::Damaged)?;
    while unfolding.goes_on().ok_or(Trouble::Damaged)? {}
    unfolding.finished().ok_or(Trouble::Damaged)
}

pub enum File {
    Jpeg(Vec<u8>),
    Png(Vec<u8>),
    Tiff(Vec<u8>),
    Webp(Vec<u8>),
}

impl File {
    pub fn pages(&self) -> Result<usize, Trouble> {
        let is_sound = match self {
            Self::Jpeg(bytes) => jpeg::look(bytes).is_some(),
            Self::Png(bytes) => png::packing(bytes).is_some(),
            Self::Webp(bytes) => webp::is_sound(bytes),
            Self::Tiff(bytes) => return tiff::pages(bytes).ok_or(Trouble::Damaged),
        };
        is_sound.then_some(1).ok_or(Trouble::Damaged)
    }

    pub fn picture(&self, page: usize) -> Result<Picture, Trouble> {
        let drawn = match self {
            Self::Jpeg(bytes) => jpeg::drawn(bytes)?,
            Self::Png(_) => return Err(Trouble::TooLarge),
            Self::Tiff(bytes) => return at_once(bytes, page),
            Self::Webp(bytes) => webp::drawn(bytes)?,
        };
        drawn.finished()
    }

    pub fn photo(self, page: usize) -> Option<(Photo, Place)> {
        match self {
            Self::Jpeg(bytes) => jpeg::look(&bytes)?.placed(bytes, None),
            Self::Png(bytes) => {
                let packing = png::packing(&bytes)?;
                let look = Look {
                    width: packing.width,
                    height: packing.height,
                    turn: 1,
                };
                let packed = png::packed(&bytes);
                drop(bytes);
                look.placed(packed, Some(packing))
            }
            Self::Tiff(bytes) => {
                let look = sheet(&bytes, page)?.1;
                let (photo, place) = look.placed(bytes, None)?;
                Some((
                    photo,
                    Place {
                        sheet: Some(page),
                        ..place
                    },
                ))
            }
            Self::Webp(_) => None,
        }
    }
}
