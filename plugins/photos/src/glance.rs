use std::io::Cursor;

use exif::{Exif, In, Reader, Tag};
use zune_jpeg::zune_core::bytestream::ZCursor;
use zune_jpeg::zune_core::colorspace::ColorSpace;
use zune_jpeg::zune_core::options::DecoderOptions;
use zune_jpeg::{JpegDecoder, JpegScale};

const SIDE: usize = 64;
const LONGEST: usize = 20_000;
const MOST_PIXELS: usize = 20_000_000;
const START_OF_JPEG: [u8; 3] = [0xff, 0xd8, 0xff];
const MOST_INSIDE: usize = 6;

pub struct Small {
    pub width: usize,
    pub height: usize,
    pub colours: Vec<u8>,
}

pub fn from_head(head: &[u8]) -> Option<String> {
    small_inside(head).as_ref().map(told)
}

pub fn small_inside(head: &[u8]) -> Option<Small> {
    let exif = read(head)?;
    let at = position(&exif, Tag::JPEGInterchangeFormat)?;
    let long = position(&exif, Tag::JPEGInterchangeFormatLength)?;
    let inside = exif.buf().get(at..at.checked_add(long)?)?;
    let small = shrunk(decoded(inside)?)?;
    Some(turned(small, turn_of(&exif)))
}

pub fn from_heic(head: &[u8]) -> Option<String> {
    let turn = read(head).map_or(1, |exif| turn_of(&exif));
    let starts = head
        .windows(START_OF_JPEG.len())
        .enumerate()
        .filter(|(_, signs)| *signs == START_OF_JPEG)
        .map(|(at, _)| at);
    let small = starts
        .take(MOST_INSIDE)
        .find_map(|at| shrunk(decoded(head.get(at..)?)?))?;
    Some(told(&turned(small, turn)))
}

pub fn from_whole(content: &[u8]) -> Option<String> {
    small_of(content).as_ref().map(told)
}

pub fn small_of(content: &[u8]) -> Option<Small> {
    let turn = read(content).map_or(1, |exif| turn_of(&exif));
    let small = shrunk(decoded(content)?)?;
    Some(turned(small, turn))
}

fn read(content: &[u8]) -> Option<Exif> {
    Reader::new()
        .continue_on_error(true)
        .read_from_container(&mut Cursor::new(content))
        .or_else(|error| error.distill_partial_result(|_| {}))
        .ok()
}

fn position(exif: &Exif, tag: Tag) -> Option<usize> {
    let found = exif.get_field(tag, In::THUMBNAIL)?.value.get_uint(0)?;
    usize::try_from(found).ok()
}

fn turn_of(exif: &Exif) -> u32 {
    exif.get_field(Tag::Orientation, In::PRIMARY)
        .and_then(|field| field.value.get_uint(0))
        .unwrap_or(1)
}

fn decoded(content: &[u8]) -> Option<Small> {
    let options = DecoderOptions::new_fast()
        .set_max_width(LONGEST)
        .set_max_height(LONGEST)
        .jpeg_set_out_colorspace(ColorSpace::RGB);
    let mut decoder = JpegDecoder::new_with_options(ZCursor::new(content), options);
    decoder.decode_headers().ok()?;
    let (width, height) = decoder.dimensions()?;
    if width * height > MOST_PIXELS {
        return None;
    }
    if width.min(height) < 8 * 16 {
        let colours = decoder.decode().ok()?;
        return is_whole(width, height, colours);
    }
    let scale = JpegScale::Eighth;
    let (width, height) = decoder.scaled_dimensions(scale)?;
    let mut colours = vec![0; decoder.scaled_output_buffer_size(scale)?];
    decoder.decode_scaled_into(scale, &mut colours).ok()?;
    is_whole(width, height, colours)
}

fn is_whole(width: usize, height: usize, colours: Vec<u8>) -> Option<Small> {
    (width > 0 && height > 0 && colours.len() >= width * height * 3).then_some(Small {
        width,
        height,
        colours,
    })
}

fn shrunk(from: Small) -> Option<Small> {
    let longest = from.width.max(from.height);
    if longest <= SIDE {
        return Some(from);
    }
    let width = (from.width * SIDE / longest).max(1);
    let height = (from.height * SIDE / longest).max(1);
    let mut colours = Vec::with_capacity(width * height * 3);
    for y in 0..height {
        let rows = y * from.height / height..((y + 1) * from.height / height);
        for x in 0..width {
            let columns = x * from.width / width..((x + 1) * from.width / width);
            colours.extend(average(&from, rows.clone(), columns)?);
        }
    }
    Some(Small {
        width,
        height,
        colours,
    })
}

fn average(
    from: &Small,
    rows: std::ops::Range<usize>,
    columns: std::ops::Range<usize>,
) -> Option<[u8; 3]> {
    let mut sum = [0_usize; 3];
    let count = (rows.len() * columns.len()).max(1);
    for y in rows {
        for x in columns.clone() {
            let at = (y * from.width + x) * 3;
            let colour = from.colours.get(at..at + 3)?;
            for (sum, part) in sum.iter_mut().zip(colour) {
                *sum += usize::from(*part);
            }
        }
    }
    Some(sum.map(|sum| u8::try_from(sum / count).unwrap_or(u8::MAX)))
}

fn turned(from: Small, turn: u32) -> Small {
    let (width, height) = if turn >= 5 {
        (from.height, from.width)
    } else {
        (from.width, from.height)
    };
    let mut colours = Vec::with_capacity(from.colours.len());
    for y in 0..height {
        for x in 0..width {
            let (right, down) = (from.width - 1, from.height - 1);
            let (old_x, old_y) = match turn {
                2 => (right - x, y),
                3 => (right - x, down - y),
                4 => (x, down - y),
                5 => (y, x),
                6 => (y, down - x),
                7 => (right - y, down - x),
                8 => (right - y, x),
                _ => (x, y),
            };
            let at = (old_y * from.width + old_x) * 3;
            colours.extend(from.colours.get(at..at + 3).unwrap_or(&[0; 3]));
        }
    }
    Small {
        width,
        height,
        colours,
    }
}

fn told(small: &Small) -> String {
    let mut seen = Vec::with_capacity(small.width * small.height * 4);
    for colour in small.colours.as_chunks::<3>().0 {
        seen.extend_from_slice(colour);
        seen.push(u8::MAX);
    }
    let hash = thumbhash::rgba_to_thumb_hash(small.width, small.height, &seen);
    hash.iter().map(|byte| format!("{byte:02x}")).collect()
}

pub fn is_worth_a_look(media_type: &str, size: i64) -> bool {
    media_type == "image/jpeg" && size <= 16 * 1024 * 1024
}

#[cfg(test)]
mod tests {
    use super::{Small, from_head, from_heic, from_whole, turned};

    const BEACH: &[u8] = include_bytes!("../tests/pictures/beach.jpg");

    #[test]
    fn a_first_glance_is_made_from_the_picture_and_stays_tiny() {
        let glance = from_whole(BEACH).unwrap_or_default();

        assert!((10..=80).contains(&glance.len()), "{glance}");
        assert!(glance.chars().all(|sign| sign.is_ascii_hexdigit()));
    }

    #[test]
    fn a_heic_shows_the_jpeg_that_lies_in_it_and_without_one_nothing() {
        let phone = include_bytes!("../tests/pictures/phone.heic").as_slice();
        let with_small = [phone, b"\xff\xd8\xff no picture", BEACH].concat();

        assert_eq!(from_heic(phone), None);
        assert!(from_heic(&with_small).is_some());
    }

    #[test]
    fn a_broken_picture_has_no_glance_and_does_no_harm() {
        assert_eq!(from_whole(b"\xff\xd8\xff\xe0 not a picture"), None);
        assert_eq!(from_whole(&BEACH[..200]), None);
        assert_eq!(from_head(b""), None);
    }

    #[test]
    fn a_picture_taken_upright_is_turned_upright() {
        let lying = || Small {
            width: 2,
            height: 1,
            colours: vec![1, 1, 1, 9, 9, 9],
        };

        let right = turned(lying(), 6);
        let left = turned(lying(), 8);

        assert_eq!((right.width, right.height), (1, 2));
        assert_eq!(right.colours, vec![1, 1, 1, 9, 9, 9]);
        assert_eq!(left.colours, vec![9, 9, 9, 1, 1, 1]);
    }
}
