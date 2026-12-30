use std::borrow::Cow;

use hayro_interpret::hayro_syntax::object::dict::keys::{DECODE, F, FILTER, MASK, SMASK};
use hayro_interpret::hayro_syntax::object::{Array, Name, Stream};
use hayro_interpret::{Image, ImageData, LumaData, RasterImage, StencilImage};
use zune_jpeg::JpegDecoder;
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;

use super::Trouble;
use super::packing::Packing;
use crate::reading::PAPER;

const MOST_OF_A_PHOTO: u64 = 14_000_000;
const MOST: u64 = 40_000_000;
const MOST_AT_ONCE: usize = 9_000_000;
const SCANNED: u32 = 3_000;

pub struct Grey {
    pub bytes: Vec<u8>,
    pub width: usize,
    pub height: usize,
}

pub struct Shown {
    pub grey: Grey,
    pub mask: Option<Grey>,
}

impl Grey {
    pub fn of(bytes: Vec<u8>, width: u32, height: u32) -> Option<Self> {
        let (width, height) = (width as usize, height as usize);
        (width > 0 && height > 0 && bytes.len() >= width * height).then_some(Self {
            bytes,
            width,
            height,
        })
    }

    pub fn at(&self, x: f64, y: f64) -> Option<u8> {
        if x < 0.0 || y < 0.0 {
            return None;
        }
        let (x, y) = (x as usize, y as usize);
        (x < self.width && y < self.height).then(|| self.bytes[y * self.width + x])
    }
}

pub fn decoded(image: &Image<'_, '_>) -> Result<Shown, Trouble> {
    let dots = u64::from(image.width()) * u64::from(image.height());
    let shown = match image {
        Image::Stencil(stencil) if dots <= MOST => stencilled(stencil),
        Image::Raster(raster) if dots <= most(raster.stream()) && !is_long(raster.stream()) => {
            photo(raster.stream())
                .map(|grey| Shown { grey, mask: None })
                .or_else(|| rastered(raster))
        }
        _ => return Err(Trouble::TooLarge),
    };
    shown.ok_or(Trouble::Damaged)
}

pub fn packings(stream: &Stream<'_>) -> Vec<Vec<u8>> {
    let dict = stream.dict();
    let one = |key| dict.get::<Name<'_>>(key).map(|name| vec![name.to_vec()]);
    let several = |key| {
        let names = dict.get::<Array<'_>>(key)?;
        Some(names.iter::<Name<'_>>().map(|name| name.to_vec()).collect())
    };
    [FILTER, F]
        .into_iter()
        .find_map(|key| one(key).or_else(|| several(key)))
        .unwrap_or_default()
}

fn is_jpeg(packing: &[u8]) -> bool {
    matches!(packing, b"DCTDecode" | b"DCT")
}

fn most(stream: &Stream<'_>) -> u64 {
    let is_photo = |packing: &Vec<u8>| is_jpeg(packing) || packing.as_slice() == b"JPXDecode";
    if packings(stream).iter().any(is_photo) {
        MOST_OF_A_PHOTO
    } else {
        MOST
    }
}

fn is_long(stream: &Stream<'_>) -> bool {
    Packing::of(stream)
        .is_some_and(|packing| packing.row().saturating_mul(packing.height) > MOST_AT_ONCE)
}

pub fn is_bare(stream: &Stream<'_>) -> bool {
    let dict = stream.dict();
    let is_covered = dict.contains_key(SMASK) || dict.contains_key(MASK);
    let is_usual = |decode: Array<'_>| {
        let ends = decode.iter::<f32>().enumerate();
        ends.fold(true, |is_usual, (at, end)| {
            is_usual && end == (at % 2) as f32
        })
    };
    !is_covered && dict.get::<Array<'_>>(DECODE).is_none_or(is_usual)
}

pub fn plain<'a>(stream: &Stream<'a>) -> Option<Cow<'a, [u8]>> {
    let is_plain =
        matches!(packings(stream).as_slice(), [only] if is_jpeg(only)) && is_bare(stream);
    is_plain.then(|| stream.raw_data())
}

pub type Jpeg<'b> = JpegDecoder<ZCursor<&'b [u8]>>;

pub fn opened(bytes: &[u8]) -> Option<(Jpeg<'_>, usize, usize)> {
    let options = DecoderOptions::default().jpeg_set_out_colorspace(ColorSpace::Luma);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    decoder.decode_headers().ok()?;
    let is_light = matches!(
        decoder.input_colorspace()?,
        ColorSpace::YCbCr | ColorSpace::Luma
    );
    let (width, height) = decoder.dimensions()?;
    is_light.then_some((decoder, width, height))
}

fn photo(stream: &Stream<'_>) -> Option<Grey> {
    let bytes = plain(stream)?;
    let (mut decoder, width, height) = opened(&bytes)?;
    if (width * height) as u64 > MOST_OF_A_PHOTO {
        return None;
    }
    Grey::of(
        decoder.decode().ok()?,
        u32::try_from(width).ok()?,
        u32::try_from(height).ok()?,
    )
}

fn mask(luma: LumaData) -> Option<Grey> {
    Grey::of(luma.data, luma.width, luma.height)
}

fn rastered(raster: &RasterImage<'_>) -> Option<Shown> {
    let mut shown = None;
    raster.with_rgba(
        |image, alpha| {
            let grey = match image {
                ImageData::Luma(luma) => mask(luma),
                ImageData::Rgb(rgb) => {
                    let grey = rgb.data.as_chunks().0.iter().map(light).collect();
                    Grey::of(grey, rgb.width, rgb.height)
                }
            };
            shown = grey.map(|grey| Shown {
                grey,
                mask: alpha.and_then(mask),
            });
        },
        Some((SCANNED, SCANNED)),
    );
    shown
}

pub fn light([red, green, blue]: &[u8; 3]) -> u8 {
    let [red, green, blue] = [*red, *green, *blue].map(u32::from);
    ((red * 77 + green * 151 + blue * 28) >> 8) as u8
}

fn stencilled(stencil: &StencilImage<'_, '_>) -> Option<Shown> {
    let mut shown = None;
    stencil.with_stencil(
        |luma, _| {
            shown = mask(luma).map(|mut mask| {
                for dot in &mut mask.bytes {
                    *dot = PAPER - *dot;
                }
                Shown {
                    grey: mask,
                    mask: None,
                }
            });
        },
        Some((SCANNED, SCANNED)),
    );
    shown
}
