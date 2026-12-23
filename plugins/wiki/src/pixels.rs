use acloud::blobs::Blob;

const HEAD: u32 = 256 * 1024;
const WIDEST: u32 = 480;

fn number(bytes: &[u8], at: usize, length: usize, is_little: bool) -> Option<u32> {
    let part = bytes.get(at..at + length)?;
    let add = |sum: u32, byte: &u8| (sum << 8) | u32::from(*byte);
    Some(if is_little {
        part.iter().rev().fold(0, add)
    } else {
        part.iter().fold(0, add)
    })
}

fn jpeg(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    loop {
        if *bytes.get(at)? != 0xff {
            return None;
        }
        let kind = *bytes.get(at + 1)?;
        if kind == 0xff {
            at += 1;
            continue;
        }
        if matches!(kind, 0xc0..=0xcf) && !matches!(kind, 0xc4 | 0xc8 | 0xcc) {
            let height = number(bytes, at + 5, 2, false)?;
            return Some((number(bytes, at + 7, 2, false)?, height));
        }
        at += 2 + usize::try_from(number(bytes, at + 2, 2, false)?).ok()?;
    }
}

fn webp(bytes: &[u8]) -> Option<(u32, u32)> {
    match bytes.get(12..16)? {
        b"VP8X" => Some((
            number(bytes, 24, 3, true)? + 1,
            number(bytes, 27, 3, true)? + 1,
        )),
        b"VP8L" => {
            let packed = number(bytes, 21, 4, true)?;
            Some(((packed & 0x3fff) + 1, ((packed >> 14) & 0x3fff) + 1))
        }
        b"VP8 " => Some((
            number(bytes, 26, 2, true)? & 0x3fff,
            number(bytes, 28, 2, true)? & 0x3fff,
        )),
        _ => None,
    }
}

fn size(bytes: &[u8]) -> Option<(u32, u32)> {
    let found = if bytes.starts_with(b"\x89PNG") {
        (number(bytes, 16, 4, false)?, number(bytes, 20, 4, false)?)
    } else if bytes.starts_with(b"GIF8") {
        (number(bytes, 6, 2, true)?, number(bytes, 8, 2, true)?)
    } else if bytes.starts_with(b"RIFF") {
        webp(bytes)?
    } else if bytes.starts_with(&[0xff, 0xd8]) {
        jpeg(bytes)?
    } else {
        return None;
    };
    (found.0 > 0 && found.1 > 0).then_some(found)
}

pub fn of(picture: &Blob) -> Option<(u32, u32)> {
    let length = picture.size.min(u64::from(HEAD));
    size(&picture.read(0, u32::try_from(length).ok()?).ok()?)
}

pub fn fitted((width, height): (u32, u32), wanted: Option<u32>) -> (u32, u32) {
    let shown = wanted.filter(|one| *one > 0).unwrap_or(width).min(WIDEST);
    let tall = u64::from(height) * u64::from(shown) / u64::from(width.max(1));
    (shown, u32::try_from(tall).unwrap_or(WIDEST).max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_tells_its_size() {
        let png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\x01\x2c\0\0\0\x78";
        assert_eq!(size(png), Some((300, 120)));
        assert_eq!(size(b"GIF89a\x40\x01\xf0\0"), Some((320, 240)));
        let jpeg = b"\xff\xd8\xff\xe0\0\x04ab\xff\xc2\0\x0b\x08\0\x78\x01\x2c";
        assert_eq!(size(jpeg), Some((300, 120)));
        let webp = b"RIFF\0\0\0\0WEBPVP8X\x0a\0\0\0\0\0\0\0\x2b\x01\0\x77\0\0";
        assert_eq!(size(webp), Some((300, 120)));
        assert_eq!(size(b"\x89PNG\r\n\x1a\nnot much"), None);
        assert_eq!(size(b"\xff\xd8\xff\xe0\xff\xffab"), None);
    }

    #[test]
    fn a_picture_keeps_its_shape_and_fits_the_page() {
        assert_eq!(fitted((300, 120), None), (300, 120));
        assert_eq!(fitted((960, 480), None), (480, 240));
        assert_eq!(fitted((300, 120), Some(150)), (150, 60));
        assert_eq!(fitted((5000, 1), Some(9000)), (480, 1));
    }
}
