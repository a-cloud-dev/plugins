use acloud::prelude::*;
use hayro_interpret::font::GlyphRun;
use hayro_interpret::kurbo::{Affine, BezPath, Rect};
use hayro_interpret::{
    BlendMode, ClipPath, Device, DrawMode, DrawProps, Image, ImageDrawProps, SoftMask,
};
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::{JpegDecoder, ScanlineReadStatus};

use super::images::{opened, plain};
use super::weave::{Field, Weave};
use crate::reading::{PAPER, Picture};

const ROWS: usize = 512;
const STRIP: usize = 64;
const MOST: usize = 50_000_000;
const MOST_BYTES: usize = 16 * 1024 * 1024;

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub width: usize,
    pub height: usize,
    pub transform: [f64; 6],
}

pub struct Photo {
    pub bytes: Vec<u8>,
    pub transform: Affine,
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
            self.found = plain(raster.stream())
                .filter(|bytes| bytes.len() <= MOST_BYTES)
                .map(|bytes| Photo {
                    bytes: bytes.into_owned(),
                    transform: props.transform,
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

pub struct Unfolding {
    decoder: JpegDecoder<ZCursor<Vec<u8>>>,
    weave: Weave,
    rows: Vec<u8>,
    wide: usize,
    next: usize,
    place: Place,
    grey: Vec<u8>,
}

impl Unfolding {
    pub fn new(bytes: Vec<u8>, place: Place) -> Option<Self> {
        let (decoder, wide, high) = opened(bytes)?;
        if wide * high > MOST || decoder.buffers_all_coefficients()? {
            return None;
        }
        let transform = Affine::new(place.transform);
        let shown = transform.transform_rect_bbox(Rect::new(0.0, 0.0, wide as f64, high as f64));
        let field = Field::new(transform, shown, (place.width, place.height));
        let is_flat = transform.determinant().abs() < f64::EPSILON || !shown.is_finite();
        if is_flat || !field.is_upright() {
            return None;
        }
        Some(Self {
            decoder,
            weave: Weave::new(&field, (wide, high), place.width),
            rows: vec![0; wide * STRIP],
            wide,
            next: 0,
            grey: vec![PAPER; place.width * place.height],
            place,
        })
    }

    pub fn goes_on(&mut self) -> Option<bool> {
        let end = self.next + ROWS;
        while self.next < end {
            if !self.strip()? {
                return Some(false);
            }
        }
        Some(true)
    }

    fn strip(&mut self) -> Option<bool> {
        let mut session = self.decoder.scanline_output();
        let read = session.read_scanlines(&mut self.rows, self.wide);
        let rows = match read.ok()? {
            ScanlineReadStatus::RowsProcessed { rows } => rows,
            ScanlineReadStatus::Complete => return Some(false),
            _ => return None,
        };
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
