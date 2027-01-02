use hayro_interpret::kurbo::Affine;

const TURN: u16 = 0x0112;
const MOST_ENTRIES: usize = 200;

pub fn turned(turn: u16, (wide, high): (f64, f64)) -> Affine {
    Affine::new(match turn {
        2 => [-1.0, 0.0, 0.0, 1.0, wide, 0.0],
        3 => [-1.0, 0.0, 0.0, -1.0, wide, high],
        4 => [1.0, 0.0, 0.0, -1.0, 0.0, high],
        5 => [0.0, 1.0, 1.0, 0.0, 0.0, 0.0],
        6 => [0.0, 1.0, -1.0, 0.0, high, 0.0],
        7 => [0.0, -1.0, -1.0, 0.0, high, wide],
        8 => [0.0, -1.0, 1.0, 0.0, 0.0, wide],
        _ => [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
    })
}

pub fn noted(exif: &[u8]) -> Option<u16> {
    let exif = exif.strip_prefix(b"Exif\0\0").unwrap_or(exif);
    let is_small_first = exif.starts_with(b"II");
    let short = |at: usize| {
        let bytes: [u8; 2] = exif.get(at..at + 2)?.try_into().ok()?;
        Some(if is_small_first {
            u16::from_le_bytes(bytes)
        } else {
            u16::from_be_bytes(bytes)
        })
    };
    let long = |at: usize| {
        let (one, two) = (usize::from(short(at)?), usize::from(short(at + 2)?));
        Some(if is_small_first {
            two << 16 | one
        } else {
            one << 16 | two
        })
    };
    let start = long(4)?;
    let many = usize::from(short(start)?).min(MOST_ENTRIES);
    let mut entries = (0..many).map(|at| start + 2 + at * 12);
    let entry = entries.find(|at| short(*at) == Some(TURN))?;
    short(entry + 8).filter(|turn| (1..=8).contains(turn))
}
