use std::io::Cursor;

use exif::{In, Reader, Tag};
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;
use zune_jpeg::{JpegDecoder, ScanlineReadStatus};

const LONGEST: usize = 1280;
const MOST_PIXELS: usize = 50_000_000;
const STRIP: usize = 64;
const STRIPS_AT_ONCE: usize = 8;

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub colours: Vec<u8>,
}

impl Picture {
    fn dot(&self, x: usize, y: usize) -> [f32; 3] {
        let at = (y.min(self.height - 1) * self.width + x.min(self.width - 1)) * 3;
        match self.colours.get(at..at + 3) {
            Some(&[red, green, blue]) => [red, green, blue].map(f32::from),
            _ => [0.0; 3],
        }
    }

    pub fn between(&self, x: f32, y: f32) -> [f32; 3] {
        let (x, y) = (x.max(0.0), y.max(0.0));
        let (left, top) = (x as usize, y as usize);
        let (along, down) = (x - left as f32, y - top as f32);
        let corners = [
            (self.dot(left, top), (1.0 - along) * (1.0 - down)),
            (self.dot(left + 1, top), along * (1.0 - down)),
            (self.dot(left, top + 1), (1.0 - along) * down),
            (self.dot(left + 1, top + 1), along * down),
        ];
        std::array::from_fn(|part| {
            corners
                .iter()
                .map(|(colour, weight)| colour[part] * weight)
                .sum()
        })
    }

    fn turned(self, turn: u32) -> Self {
        if !(2..=8).contains(&turn) {
            return self;
        }
        let (width, height) = if turn >= 5 {
            (self.height, self.width)
        } else {
            (self.width, self.height)
        };
        let (right, down) = (self.width - 1, self.height - 1);
        let mut colours = Vec::with_capacity(self.colours.len());
        for y in 0..height {
            for x in 0..width {
                let (x, y) = match turn {
                    2 => (right - x, y),
                    3 => (right - x, down - y),
                    4 => (x, down - y),
                    5 => (y, x),
                    6 => (y, down - x),
                    7 => (right - y, down - x),
                    _ => (right - y, x),
                };
                let at = (y * self.width + x) * 3;
                colours.extend(self.colours.get(at..at + 3).unwrap_or(&[0; 3]));
            }
        }
        Self {
            width,
            height,
            colours,
        }
    }
}

pub struct Unfolding {
    decoder: JpegDecoder<ZCursor<Vec<u8>>>,
    turn: u32,
    wide: usize,
    times: usize,
    rows: Vec<u8>,
    sums: Vec<u32>,
    lines: usize,
    small: Picture,
}

fn turn_of(content: &[u8]) -> u32 {
    let exif = Reader::new()
        .continue_on_error(true)
        .read_from_container(&mut Cursor::new(content))
        .or_else(|error| error.distill_partial_result(|_| {}));
    exif.ok()
        .and_then(|exif| {
            exif.get_field(Tag::Orientation, In::PRIMARY)?
                .value
                .get_uint(0)
        })
        .unwrap_or(1)
}

impl Unfolding {
    pub fn new(content: Vec<u8>) -> Option<Self> {
        let turn = turn_of(&content);
        let options = DecoderOptions::new_fast().jpeg_set_out_colorspace(ColorSpace::RGB);
        let mut decoder = JpegDecoder::new_with_options(ZCursor::new(content), options);
        decoder.decode_headers().ok()?;
        let (wide, high) = decoder.dimensions()?;
        let is_fit = wide > 0 && high > 0 && wide.checked_mul(high)? <= MOST_PIXELS;
        if !is_fit || decoder.buffers_all_coefficients()? {
            return None;
        }
        let times = wide.max(high).div_ceil(LONGEST);
        let (width, height) = ((wide / times).max(1), (high / times).max(1));
        Some(Self {
            decoder,
            turn,
            wide,
            times,
            rows: vec![0; wide * STRIP * 3],
            sums: vec![0; width * 3],
            lines: 0,
            small: Picture {
                width,
                height,
                colours: Vec::with_capacity(width * height * 3),
            },
        })
    }

    pub fn goes_on(&mut self) -> Option<bool> {
        for _ in 0..STRIPS_AT_ONCE {
            if !self.strip()? {
                return Some(false);
            }
        }
        Some(true)
    }

    fn strip(&mut self) -> Option<bool> {
        let read = self
            .decoder
            .scanline_output()
            .read_scanlines(&mut self.rows, self.wide * 3);
        let rows = match read.ok()? {
            ScanlineReadStatus::RowsProcessed { rows } => rows,
            ScanlineReadStatus::Complete => return Some(false),
            _ => return None,
        };
        for row in 0..rows {
            self.add(row);
            if self.lines == self.times {
                self.line_ends();
            }
        }
        Some(rows > 0)
    }

    fn add(&mut self, row: usize) {
        let from = row * self.wide * 3;
        let row = self.rows.get(from..from + self.wide * 3).unwrap_or(&[]);
        let boxes = row.chunks_exact(self.times * 3);
        for (sum, dots) in self.sums.as_chunks_mut::<3>().0.iter_mut().zip(boxes) {
            for dot in dots.as_chunks::<3>().0 {
                sum[0] += u32::from(dot[0]);
                sum[1] += u32::from(dot[1]);
                sum[2] += u32::from(dot[2]);
            }
        }
        self.lines += 1;
    }

    fn line_ends(&mut self) {
        let whole = u32::try_from(self.times * self.times).unwrap_or(u32::MAX);
        let sums = self.sums.iter_mut();
        self.small.colours.extend(sums.map(|sum| {
            let colour = (std::mem::take(sum) + whole / 2) / whole;
            u8::try_from(colour).unwrap_or(u8::MAX)
        }));
        self.lines = 0;
    }

    pub fn finished(self) -> Option<Picture> {
        let Picture { width, height, .. } = self.small;
        let mut small = self.small;
        let is_whole = small.colours.len() >= width * height * 3;
        small.colours.truncate(width * height * 3);
        is_whole.then(|| small.turned(self.turn))
    }
}
