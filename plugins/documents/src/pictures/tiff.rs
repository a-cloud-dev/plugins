use std::io::Cursor;

use tiff::ColorType;
use tiff::decoder::{Decoder, DecodingResult};
use tiff::tags::Tag;

use crate::pdf::images::light;
use crate::pdf::packing::lit;

const MOST: usize = 36_000_000;
const MOST_AT_ONCE: usize = 4_000_000;
const MOST_LIGHT: usize = 30_000_000;
const ROWS: usize = 64;
const MOST_PAGES: usize = 500;

type Tiff<'b> = Decoder<Cursor<&'b [u8]>>;

pub fn pages(bytes: &[u8]) -> Option<usize> {
    let mut decoder = Decoder::new(Cursor::new(bytes)).ok()?;
    let mut pages = 1;
    while pages < MOST_PAGES && decoder.more_images() && decoder.next_image().is_ok() {
        pages += 1;
    }
    Some(pages)
}

enum Sort {
    Bits { bits: usize, shades: Vec<u8> },
    Whole { channels: usize },
}

impl Sort {
    fn of(decoder: &mut Tiff<'_>) -> Option<Self> {
        let ramp = |bits: u8| {
            let most = (1_usize << bits) - 1;
            (0..=most).map(|at| (at * 255 / most) as u8).collect()
        };
        Some(match decoder.colortype().ok()? {
            ColorType::Gray(bits @ (1 | 2 | 4)) => Self::Bits {
                bits: usize::from(bits),
                shades: ramp(bits),
            },
            ColorType::Gray(8 | 16) => Self::Whole { channels: 1 },
            ColorType::GrayA(8 | 16) => Self::Whole { channels: 2 },
            ColorType::RGB(8 | 16) | ColorType::YCbCr(8) => Self::Whole { channels: 3 },
            ColorType::RGBA(8 | 16) => Self::Whole { channels: 4 },
            _ => return None,
        })
    }

    fn row(&self, wide: usize) -> usize {
        match self {
            Self::Bits { bits, .. } => (wide * bits).div_ceil(8),
            Self::Whole { channels } => wide * channels,
        }
    }

    fn grey(&self, row: &[u8], out: &mut [u8]) {
        match self {
            Self::Bits { bits, shades } => {
                for (at, out) in out.iter_mut().enumerate() {
                    let bit = at * bits;
                    let dot = row[bit / 8] >> (8 - bits - bit % 8);
                    *out = shades[usize::from(dot) & (shades.len() - 1)];
                }
            }
            Self::Whole { channels: 1 } => out.copy_from_slice(&row[..out.len()]),
            Self::Whole { channels: 3 } => {
                for (out, dot) in out.iter_mut().zip(row.as_chunks().0) {
                    *out = light(dot);
                }
            }
            Self::Whole { channels } => {
                for (out, dot) in out.iter_mut().zip(row.chunks_exact(*channels)) {
                    *out = lit(dot, *channels);
                }
            }
        }
    }
}

fn whole(result: DecodingResult) -> Option<Vec<u8>> {
    match result {
        DecodingResult::U8(bytes) => Some(bytes),
        DecodingResult::U16(shorts) => {
            Some(shorts.into_iter().map(|one| (one >> 8) as u8).collect())
        }
        _ => None,
    }
}

fn flat<'b>(decoder: &mut Tiff<'b>, bytes: &'b [u8]) -> Option<&'b [u8]> {
    let mut told = |tag| decoder.find_tag_unsigned::<u32>(tag).ok().flatten();
    let is_flat = told(Tag::Compression).unwrap_or(1) == 1
        && told(Tag::PlanarConfiguration).unwrap_or(1) == 1
        && told(Tag::PhotometricInterpretation)? != 0;
    let start = told(Tag::StripOffsets)? as usize;
    let is_byte = matches!(
        decoder.colortype().ok()?,
        ColorType::Gray(1 | 2 | 4 | 8) | ColorType::RGB(8) | ColorType::RGBA(8)
    );
    let is_whole = decoder.strip_count().ok()? == 1;
    if is_flat && is_byte && is_whole {
        bytes.get(start..)
    } else {
        None
    }
}

pub struct Bands<'b> {
    decoder: Tiff<'b>,
    flat: Option<&'b [u8]>,
    sort: Sort,
    pub width: usize,
    pub height: usize,
    chunk: (usize, usize),
    band: Vec<u8>,
    ready: usize,
    next: usize,
}

impl<'b> Bands<'b> {
    pub fn new(bytes: &'b [u8], page: usize) -> Option<Self> {
        let mut decoder = Decoder::new(Cursor::new(bytes)).ok()?;
        decoder.seek_to_image(page).ok()?;
        let (width, height) = decoder.dimensions().ok()?;
        let (wide, high) = decoder.chunk_dimensions();
        let [width, height, wide, high] = [width, height, wide, high].map(|side| side as usize);
        let sort = Sort::of(&mut decoder)?;
        let flat = flat(&mut decoder, bytes);
        let high = high.min(height);
        let high = if flat.is_some() { high.min(ROWS) } else { high };
        let is_sound = width > 0
            && wide > 0
            && high > 0
            && width.checked_mul(height)? <= MOST
            && sort.row(wide).checked_mul(high)? <= MOST_AT_ONCE;
        is_sound.then(|| Self {
            decoder,
            flat,
            sort,
            width,
            height,
            chunk: (wide, high),
            band: vec![255; width * high],
            ready: 0,
            next: 0,
        })
    }

    pub fn is_light(&mut self) -> bool {
        let packing = self.decoder.find_tag_unsigned::<u16>(Tag::Compression);
        let is_packed = !matches!(packing, Ok(None | Some(1)));
        !is_packed && self.sort.row(self.width) * self.height <= MOST_LIGHT
    }

    pub fn turn(&mut self) -> u16 {
        let turn = self.decoder.get_tag_u32(Tag::Orientation).unwrap_or(1);
        u16::try_from(turn).unwrap_or(1)
    }

    pub fn rows(&mut self, out: &mut [u8]) -> Option<usize> {
        if self.ready == 0 && self.next < self.height {
            self.load()?;
        }
        let start = self.next % self.chunk.1 * self.width;
        let many = self.ready.min(out.len() / self.width);
        let size = many * self.width;
        out[..size].copy_from_slice(&self.band[start..start + size]);
        self.ready -= many;
        self.next += many;
        Some(many)
    }

    fn load(&mut self) -> Option<()> {
        let (wide, high) = self.chunk;
        self.ready = high.min(self.height - self.next);
        if let Some(flat) = self.flat {
            let row = self.sort.row(self.width);
            let lines = flat.get(self.next * row..)?.chunks_exact(row);
            let band = self.band.chunks_exact_mut(self.width);
            for (line, out) in lines.zip(band).take(self.ready) {
                self.sort.grey(line, out);
            }
            return Some(());
        }
        let across = self.width.div_ceil(wide);
        for column in 0..across {
            let chunk = u32::try_from(self.next / high * across + column).ok()?;
            let own = self.decoder.chunk_data_dimensions(chunk).0 as usize;
            let bytes = whole(self.decoder.read_chunk(chunk).ok()?)?;
            let lines = bytes.chunks_exact(self.sort.row(own).max(1));
            for (at, line) in lines.take(high).enumerate() {
                let start = at * self.width + column * wide;
                self.sort.grey(line, self.band.get_mut(start..start + own)?);
            }
        }
        Some(())
    }
}
