use acloud::prelude::*;
use hayro_interpret::font::GlyphRun;
use hayro_interpret::kurbo::{Affine, BezPath, Rect};
use hayro_interpret::{
    BlendMode, ClipPath, Device, DrawMode, DrawProps, Image, ImageDrawProps, SoftMask,
};
use zune_jpeg::ScanlineReadStatus;

use super::images::{Jpeg, opened, plain};
use super::packing::{Packing, packed};
use super::unpacked::Unpacked;
use super::weave::{Field, Weave};
use crate::pictures::tiff::Bands;
use crate::reading::{PAPER, Picture};

const ROWS: usize = 512;
const STRIP: usize = 64;
const ROUND: usize = 1_000_000;
const MOST: usize = 50_000_000;
const MOST_BYTES: usize = 16 * 1024 * 1024;

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub width: usize,
    pub height: usize,
    pub transform: [f64; 6],
    pub packing: Option<Packing>,
    pub sheet: Option<usize>,
}

pub struct Photo {
    pub bytes: Vec<u8>,
    pub transform: Affine,
    pub packing: Option<Packing>,
}

#[derive(Default)]
pub struct Finder {
    found: Option<Photo>,
    seen: usize,
}

impl Finder {
    pub fn only(self) -> Option<Photo> {
        self.found.filter(|_| self.seen == 1)
    }
}

impl<'a> Device<'a> for Finder {
    fn draw_image(&mut self, image: Image<'a, '_>, props: ImageDrawProps<'a>) {
        self.seen += 1;
        if let Image::Raster(raster) = image {
            let stream = raster.stream();
            let packing = Packing::of(stream);
            self.found = plain(stream)
                .or_else(|| packing.as_ref().and_then(|_| packed(stream)))
                .filter(|bytes| bytes.len() <= MOST_BYTES)
                .map(|bytes| Photo {
                    bytes: bytes.into_owned(),
                    transform: props.transform,
                    packing,
                });
        }
    }

    fn draw_path(&mut self, _: &BezPath, _: DrawProps<'a>, _: &DrawMode) {}
    fn draw_glyph_run(&mut self, _: &GlyphRun<'_, 'a>, _: DrawProps<'a>, _: &DrawMode) {}
    fn push_clip_path(&mut self, _: &ClipPath) {}
    fn push_transparency_group(
        &mut self,
        _: f32,
        _: Option<SoftMask<'a>>,
        _: BlendMode,
        _: bool,
        _: bool,
    ) {
    }
    fn pop_clip(&mut self) {}
    fn pop_transparency_group(&mut self) {}
}

enum Source<'b> {
    Photo(Box<Jpeg<'b>>),
    Packed(Unpacked<'b>),
    Sheet(Box<Bands<'b>>),
}

impl Source<'_> {
    fn rows(&mut self, out: &mut [u8], wide: usize) -> Option<usize> {
        match self {
            Self::Packed(unpacked) => unpacked.rows(out),
            Self::Sheet(bands) => bands.rows(out),
            Self::Photo(decoder) => {
                let read = decoder.scanline_output().read_scanlines(out, wide);
                match read.ok()? {
                    ScanlineReadStatus::RowsProcessed { rows } => Some(rows),
                    ScanlineReadStatus::Complete => Some(0),
                    _ => None,
                }
            }
        }
    }
}

fn source<'b>(bytes: &'b [u8], place: &Place) -> Option<(Source<'b>, usize, usize)> {
    if let Some(sheet) = place.sheet {
        let bands = Bands::new(bytes, sheet)?;
        let (wide, high) = (bands.width, bands.height);
        return Some((Source::Sheet(Box::new(bands)), wide, high));
    }
    if let Some(packing) = place.packing.clone() {
        let (wide, high) = (packing.width, packing.height);
        let unpacked = Unpacked::new(bytes, packing, MOST)?;
        return Some((Source::Packed(unpacked), wide, high));
    }
    let (decoder, wide, high) = opened(bytes)?;
    let is_small = wide * high <= MOST && !decoder.buffers_all_coefficients()?;
    is_small.then(|| (Source::Photo(Box::new(decoder)), wide, high))
}

pub struct Unfolding<'b> {
    source: Source<'b>,
    weave: Weave,
    rows: Vec<u8>,
    wide: usize,
    next: usize,
    round: usize,
    place: Place,
    grey: Vec<u8>,
}

impl<'b> Unfolding<'b> {
    pub fn new(bytes: &'b [u8], place: Place) -> Option<Self> {
        let (source, wide, high) = source(bytes, &place)?;
        let round = match &place.packing {
            Some(packing) => (ROUND / packing.row().max(1)).clamp(STRIP, ROWS),
            None if place.sheet.is_some() => STRIP,
            None => ROWS,
        };
        let transform = Affine::new(place.transform);
        let shown = transform.transform_rect_bbox(Rect::new(0.0, 0.0, wide as f64, high as f64));
        let field = Field::new(transform, shown, (place.width, place.height));
        let is_flat = transform.determinant().abs() < f64::EPSILON || !shown.is_finite();
        if is_flat || !field.is_upright() {
            return None;
        }
        Some(Self {
            source,
            weave: Weave::new(&field, (wide, high), place.width),
            rows: vec![0; wide * STRIP],
            wide,
            next: 0,
            round,
            grey: vec![PAPER; place.width * place.height],
            place,
        })
    }

    pub fn goes_on(&mut self) -> Option<bool> {
        let end = self.next + self.round;
        while self.next < end {
            if !self.strip()? {
                return Some(false);
            }
        }
        Some(true)
    }

    fn strip(&mut self) -> Option<bool> {
        let rows = self.source.rows(&mut self.rows, self.wide)?;
        for row in self.rows.chunks_exact(self.wide).take(rows) {
            self.weave.row(self.next, row, &mut self.grey);
            self.next += 1;
        }
        Some(rows > 0)
    }

    pub fn finished(self) -> Option<Picture> {
        Picture::new(self.grey, self.place.width, self.place.height)
    }
}
