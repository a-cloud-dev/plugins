use std::borrow::Cow;

use acloud::prelude::*;
use hayro_interpret::hayro_syntax::object::dict::keys::{
    BITS_PER_COMPONENT, COLORS, COLORSPACE, COLUMNS, DECODE, DECODE_PARMS, DEVICE_GRAY, DEVICE_RGB,
    HEIGHT, ICC_BASED, INDEXED, N, PREDICTOR, WIDTH,
};
use hayro_interpret::hayro_syntax::object::{Array, Dict, Name, Object, Stream};

use super::images::{is_bare, light, packings};
use super::letters::unlettered;

const MOST_COLOURS: usize = 256;

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told {
    Plainly,
    ByLeft,
    ByRow,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Packing {
    pub width: usize,
    pub height: usize,
    pub bits: usize,
    pub channels: usize,
    pub shades: Vec<u8>,
    pub told: Told,
}

fn is_lettered(packing: &[u8]) -> bool {
    matches!(packing, b"ASCII85Decode" | b"A85")
}

pub fn packed<'a>(stream: &Stream<'a>) -> Option<Cow<'a, [u8]>> {
    let raw = stream.raw_data();
    if packings(stream)
        .first()
        .is_some_and(|first| is_lettered(first))
    {
        unlettered(&raw).map(Cow::Owned)
    } else {
        Some(raw)
    }
}

impl Packing {
    pub fn of(stream: &Stream<'_>) -> Option<Self> {
        let packings = packings(stream);
        let inner = match packings.as_slice() {
            [first, inner] if is_lettered(first) => inner,
            [only] => only,
            _ => return None,
        };
        if !matches!(inner.as_slice(), b"FlateDecode" | b"Fl") || !is_bare(stream) {
            return None;
        }
        let dict = stream.dict();
        let bits = dict.get::<usize>(BITS_PER_COMPONENT)?;
        let space = dict.get::<Object<'_>>(COLORSPACE)?;
        if is_table(&space) && dict.contains_key(DECODE) {
            return None;
        }
        let shades = shades(&space, bits)?;
        let mut packing = Self {
            width: dict.get::<usize>(WIDTH)?,
            height: dict.get::<usize>(HEIGHT)?,
            bits,
            channels: if shades.is_empty() { 3 } else { 1 },
            shades,
            told: Told::Plainly,
        };
        packing.told = packing.told_by(&parameters(dict))?;
        Some(packing)
    }

    fn told_by(&self, parameters: &Dict<'_>) -> Option<Told> {
        let told = match parameters.get::<u32>(PREDICTOR).unwrap_or(1) {
            1 => return Some(Told::Plainly),
            2 if self.bits == 8 => Told::ByLeft,
            10..=15 => Told::ByRow,
            _ => return None,
        };
        let is_fitting = parameters.get::<usize>(COLUMNS).unwrap_or(1) == self.width
            && parameters.get::<usize>(COLORS).unwrap_or(1) == self.channels
            && parameters.get::<usize>(BITS_PER_COMPONENT).unwrap_or(8) == self.bits;
        is_fitting.then_some(told)
    }

    pub fn row(&self) -> usize {
        (self.width * self.channels * self.bits).div_ceil(8)
    }

    pub fn step(&self) -> usize {
        (self.channels * self.bits).div_ceil(8)
    }

    pub fn is_sound(&self, most: usize) -> bool {
        let dots = self.width.checked_mul(self.height);
        dots.is_some_and(|dots| (1..=most).contains(&dots))
            && match self.shades.len() {
                0 => matches!(self.bits, 8 | 16) && (1..=4).contains(&self.channels),
                many => {
                    self.channels == 1
                        && matches!(self.bits, 1 | 2 | 4 | 8)
                        && many == 1 << self.bits
                }
            }
    }

    pub fn grey(&self, line: &[u8], out: &mut [u8]) {
        if self.shades.is_empty() && self.channels == 3 && self.bits == 8 {
            for (out, dot) in out.iter_mut().zip(line.as_chunks().0) {
                *out = light(dot);
            }
        } else if self.shades.is_empty() {
            let dots = line.chunks_exact(self.step());
            for (out, dot) in out.iter_mut().zip(dots) {
                *out = lit(dot, self.channels);
            }
        } else if self.bits == 8 {
            for (out, dot) in out.iter_mut().zip(line) {
                *out = self.shades[usize::from(*dot)];
            }
        } else {
            for (at, out) in out.iter_mut().enumerate() {
                let bit = at * self.bits;
                let dot = line[bit / 8] >> (8 - self.bits - bit % 8);
                *out = self.shades[usize::from(dot) & (self.shades.len() - 1)];
            }
        }
    }
}

pub fn lit(dot: &[u8], channels: usize) -> u8 {
    let each = dot.len() / channels;
    let of = |at: usize| dot[at * each];
    let shade = if channels > 2 {
        light(&[of(0), of(1), of(2)])
    } else {
        of(0)
    };
    match channels {
        2 | 4 => over_paper(shade, of(channels - 1)),
        _ => shade,
    }
}

pub fn over_paper(shade: u8, cover: u8) -> u8 {
    let (shade, cover) = (u32::from(shade), u32::from(cover));
    ((shade * cover + 255 * (255 - cover)) / 255) as u8
}

fn parameters<'a>(dict: &Dict<'a>) -> Dict<'a> {
    let last = || {
        dict.get::<Array<'_>>(DECODE_PARMS)?
            .iter::<Object<'_>>()
            .last()?
            .into_dict()
    };
    dict.get::<Dict<'_>>(DECODE_PARMS)
        .or_else(last)
        .unwrap_or_default()
}

fn shades(space: &Object<'_>, bits: usize) -> Option<Vec<u8>> {
    if !matches!(bits, 1 | 2 | 4 | 8) {
        return None;
    }
    let many = 1 << bits;
    if is_table(space) {
        return table_shades(&table(space)?, many);
    }
    match channels(space)? {
        1 => Some((0..many).map(|at| (at * 255 / (many - 1)) as u8).collect()),
        3 if bits == 8 => Some(Vec::new()),
        _ => None,
    }
}

fn channels(space: &Object<'_>) -> Option<usize> {
    let of_name = |name: &Name<'_>| match &**name {
        DEVICE_GRAY | b"CalGray" => Some(1),
        DEVICE_RGB | b"CalRGB" => Some(3),
        _ => None,
    };
    match space {
        Object::Name(name) => of_name(name),
        Object::Array(array) => {
            let mut parts = array.flex_iter();
            let name = parts.next::<Name<'_>>()?;
            if &*name == ICC_BASED {
                return parts.next::<Stream<'_>>()?.dict().get::<usize>(N);
            }
            of_name(&name)
        }
        _ => None,
    }
}

struct Table {
    colours: usize,
    bytes: Vec<u8>,
}

fn is_table(space: &Object<'_>) -> bool {
    matches!(space, Object::Array(array) if array
        .flex_iter()
        .next::<Name<'_>>()
        .is_some_and(|name| &*name == INDEXED))
}

fn table(space: &Object<'_>) -> Option<Table> {
    let Object::Array(array) = space else {
        return None;
    };
    let mut parts = array.iter::<Object<'_>>();
    let colours = channels(&parts.nth(1)?)?;
    let bytes = match parts.nth(1)? {
        Object::String(text) => text.as_bytes().to_vec(),
        Object::Stream(stream) => stream.decoded_data().ok()?.into_owned(),
        _ => return None,
    };
    Some(Table { colours, bytes })
}

fn table_shades(table: &Table, many: usize) -> Option<Vec<u8>> {
    let mut shades: Vec<u8> = match table.colours {
        1 => table.bytes.iter().take(MOST_COLOURS).copied().collect(),
        3 => {
            let colours = table.bytes.as_chunks().0.iter();
            colours.take(MOST_COLOURS).map(light).collect()
        }
        _ => return None,
    };
    let last = *shades.last()?;
    shades.resize(many, last);
    Some(shades)
}
