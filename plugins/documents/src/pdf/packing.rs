use acloud::prelude::*;
use hayro_interpret::hayro_syntax::object::dict::keys::{
    BITS_PER_COMPONENT, COLORS, COLORSPACE, COLUMNS, DECODE, DECODE_PARMS, DEVICE_GRAY, DEVICE_RGB,
    HEIGHT, ICC_BASED, INDEXED, N, PREDICTOR, WIDTH,
};
use hayro_interpret::hayro_syntax::object::{Array, Dict, Name, Object, Stream};

use super::images::{is_bare, light, packings};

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
    pub shades: Vec<u8>,
    pub told: Told,
}

impl Packing {
    pub fn of(stream: &Stream<'_>) -> Option<Self> {
        let is_flate = matches!(packings(stream).as_slice(), [only] if only == b"FlateDecode");
        if !is_flate || !is_bare(stream) {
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
            && parameters.get::<usize>(COLORS).unwrap_or(1) == self.colours()
            && parameters.get::<usize>(BITS_PER_COMPONENT).unwrap_or(8) == self.bits;
        is_fitting.then_some(told)
    }

    pub fn colours(&self) -> usize {
        if self.shades.is_empty() { 3 } else { 1 }
    }

    pub fn row(&self) -> usize {
        (self.width * self.colours() * self.bits).div_ceil(8)
    }

    pub fn step(&self) -> usize {
        (self.colours() * self.bits).div_ceil(8)
    }

    pub fn is_sound(&self, most: usize) -> bool {
        let dots = self.width.checked_mul(self.height);
        dots.is_some_and(|dots| (1..=most).contains(&dots))
            && match self.shades.len() {
                0 => self.bits == 8,
                many => matches!(self.bits, 1 | 2 | 4 | 8) && many == 1 << self.bits,
            }
    }

    pub fn grey(&self, line: &[u8], out: &mut [u8]) {
        if self.shades.is_empty() {
            for (out, dot) in out.iter_mut().zip(line.as_chunks().0) {
                *out = light(dot);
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

fn parameters<'a>(dict: &Dict<'a>) -> Dict<'a> {
    let first = || {
        dict.get::<Array<'_>>(DECODE_PARMS)?
            .iter::<Object<'_>>()
            .next()?
            .into_dict()
    };
    dict.get::<Dict<'_>>(DECODE_PARMS)
        .or_else(first)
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
