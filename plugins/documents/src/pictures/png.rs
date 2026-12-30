use crate::pdf::images::light;
use crate::pdf::packing::{Packing, Told, over_paper};

const HEAD: usize = 8;
const FRAME: usize = 12;

struct Part<'b> {
    name: &'b [u8],
    bytes: &'b [u8],
}

fn number(bytes: &[u8], at: usize) -> Option<usize> {
    let bytes: [u8; 4] = bytes.get(at..at + 4)?.try_into().ok()?;
    usize::try_from(u32::from_be_bytes(bytes)).ok()
}

fn parts(file: &[u8]) -> impl Iterator<Item = Part<'_>> {
    let mut at = HEAD;
    std::iter::from_fn(move || {
        let size = number(file, at)?;
        let start = at + HEAD;
        let part = Part {
            name: file.get(at + 4..start)?,
            bytes: file.get(start..start.checked_add(size)?)?,
        };
        at = start + size + FRAME - HEAD;
        Some(part)
    })
}

pub fn packed(file: &[u8]) -> Vec<u8> {
    let data = || parts(file).filter(|part| part.name == b"IDAT");
    let mut packed = Vec::with_capacity(data().map(|part| part.bytes.len()).sum());
    data().for_each(|part| packed.extend_from_slice(part.bytes));
    packed
}

fn table(file: &[u8], many: usize) -> Option<Vec<u8>> {
    let of = |name: &[u8]| parts(file).find(|part| part.name == name);
    let covers = of(b"tRNS").map_or(&[][..], |part| part.bytes);
    let colours = of(b"PLTE")?.bytes.as_chunks().0;
    let shade = |(at, colour)| over_paper(light(colour), covers.get(at).copied().unwrap_or(255));
    let mut shades: Vec<u8> = colours.iter().enumerate().take(many).map(shade).collect();
    let last = *shades.last()?;
    shades.resize(many, last);
    Some(shades)
}

pub fn packing(file: &[u8]) -> Option<Packing> {
    let head = parts(file).next().filter(|part| part.name == b"IHDR")?;
    let (width, height) = (number(head.bytes, 0)?, number(head.bytes, 4)?);
    let [bits, sort, _, _, woven] = *head.bytes.get(8..13)?.as_array()?;
    let bits = usize::from(bits);
    let is_small = matches!(bits, 1 | 2 | 4 | 8);
    let is_large = matches!(bits, 8 | 16);
    let many = 1_usize << bits.min(8);
    let ramp = || (0..many).map(|at| (at * 255 / (many - 1)) as u8).collect();
    let (channels, shades) = match sort {
        0 if is_small => (1, ramp()),
        0 if is_large => (1, Vec::new()),
        2 if is_large => (3, Vec::new()),
        3 if is_small => (1, table(file, many)?),
        4 if is_large => (2, Vec::new()),
        6 if is_large => (4, Vec::new()),
        _ => return None,
    };
    (woven == 0 && width > 0 && height > 0).then_some(Packing {
        width,
        height,
        bits,
        channels,
        shades,
        told: Told::ByRow,
    })
}
