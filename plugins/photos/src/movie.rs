use std::io::{self, Read, Seek, SeekFrom};

use crate::days;
use crate::reading::{Facts, clean};

const SINCE_1904: i64 = 2_082_844_800;
const LARGEST_HEAD: u64 = 16 * 1024 * 1024;
const MOST_BOXES: usize = 10_000;

type Named<'a> = ([u8; 4], &'a [u8]);

fn number(bytes: &[u8], at: usize, length: usize) -> Option<u64> {
    let found = bytes.get(at..at.checked_add(length)?)?;
    Some(
        found
            .iter()
            .fold(0, |sum, byte| (sum << 8) | u64::from(*byte)),
    )
}

fn boxes(mut inside: &[u8]) -> Vec<Named<'_>> {
    let mut found = Vec::new();
    while found.len() < MOST_BOXES
        && let Some((head, _)) = inside.split_at_checked(8)
        && let Some(size) = number(head, 0, 4).and_then(|size| usize::try_from(size).ok())
        && let Some((whole, rest)) = inside.split_at_checked(size.max(8))
    {
        found.push(([head[4], head[5], head[6], head[7]], &whole[8..]));
        inside = rest;
    }
    found
}

fn first<'a>(inside: &'a [u8], name: &[u8; 4]) -> Option<&'a [u8]> {
    boxes(inside)
        .into_iter()
        .find(|(found, _)| found == name)
        .map(|(_, content)| content)
}

fn movie_box(content: &mut (impl Read + Seek)) -> io::Result<Option<Vec<u8>>> {
    let mut at = 0;
    for _ in 0..MOST_BOXES {
        content.seek(SeekFrom::Start(at))?;
        let mut head = Vec::new();
        content.by_ref().take(16).read_to_end(&mut head)?;
        let Some(short) = number(&head, 0, 4) else {
            return Ok(None);
        };
        let (size, skip) = if short == 1 {
            (number(&head, 8, 8).unwrap_or_default(), 16)
        } else {
            (short, 8)
        };
        if size < skip {
            return Ok(None);
        }
        if head.get(4..8) == Some(b"moov") {
            if size > LARGEST_HEAD {
                return Ok(None);
            }
            content.seek(SeekFrom::Start(at + skip))?;
            let mut inside = Vec::new();
            content
                .by_ref()
                .take(size - skip)
                .read_to_end(&mut inside)?;
            return Ok(Some(inside));
        }
        at = at.checked_add(size).ok_or(io::ErrorKind::InvalidData)?;
    }
    Ok(None)
}

fn lasting(header: &[u8]) -> Option<(i64, i32)> {
    let is_long = header.first() == Some(&1);
    let (width, start) = if is_long { (8, 4) } else { (4, 4) };
    let made = i64::try_from(number(header, start, width)?).ok()?;
    let scale = number(header, start + 2 * width, 4)?;
    let length = number(header, start + 2 * width + 4, width)?;
    let seconds = length.checked_div(scale).unwrap_or_default();
    Some((made, i32::try_from(seconds).unwrap_or(i32::MAX)))
}

fn size_of(track: &[u8]) -> Option<(i32, i32)> {
    let header = first(track, b"tkhd")?;
    let matrix = if header.first() == Some(&1) { 52 } else { 40 };
    let side = |at| number(header, at, 4).and_then(|fixed| i32::try_from(fixed >> 16).ok());
    let (width, height) = (side(matrix + 36)?, side(matrix + 40)?);
    let is_turned = number(header, matrix, 4)? == 0 && number(header, matrix + 4, 4)? != 0;
    (width > 0 && height > 0).then_some(if is_turned {
        (height, width)
    } else {
        (width, height)
    })
}

fn keyed<'a>(movie: &'a [u8], wanted: &str) -> Option<&'a str> {
    let meta = first(movie, b"meta")?;
    let meta = if first(meta, b"keys").is_some() {
        meta
    } else {
        meta.get(4..)?
    };
    let keys = first(meta, b"keys")?.get(8..)?;
    let at = boxes(keys)
        .iter()
        .position(|(_, name)| *name == wanted.as_bytes())?;
    let index = u32::try_from(at + 1).ok()?.to_be_bytes();
    let data = first(first(first(meta, b"ilst")?, &index)?, b"data")?;
    std::str::from_utf8(data.get(8..)?).ok()
}

fn told<'a>(movie: &'a [u8], name: &[u8; 4]) -> Option<&'a str> {
    std::str::from_utf8(first(first(movie, b"udta")?, name)?.get(4..)?).ok()
}

fn place(text: &str) -> Option<(f64, f64)> {
    let second = text.get(1..)?.find(['+', '-'])? + 1;
    let rest = text.get(second..)?;
    let end = rest
        .get(1..)?
        .find(['+', '-', '/'])
        .map_or(rest.len(), |end| end + 1);
    let found: (f64, f64) = (
        text.get(..second)?.parse().ok()?,
        rest.get(..end)?.parse().ok()?,
    );
    (found.0.abs() <= 90.0 && found.1.abs() <= 180.0).then_some(found)
}

pub fn facts(content: &mut (impl Read + Seek)) -> io::Result<Option<Facts>> {
    let Some(movie) = movie_box(content)? else {
        return Ok(None);
    };
    let (made, seconds) = first(&movie, b"mvhd").and_then(lasting).unwrap_or_default();
    let (width, height) = boxes(&movie)
        .iter()
        .filter(|(name, _)| name == b"trak")
        .find_map(|(_, track)| size_of(track))
        .unwrap_or_default();
    let said = keyed(&movie, "com.apple.quicktime.creationdate").and_then(days::parsed);
    let words = |key| keyed(&movie, key).map(clean).unwrap_or_default();
    let camera = [
        words("com.apple.quicktime.make"),
        words("com.apple.quicktime.model"),
    ];
    Ok(Some(Facts {
        taken: said.or((made > SINCE_1904).then_some(made - SINCE_1904)),
        width,
        height,
        seconds,
        camera: camera.join(" ").trim().to_owned(),
        place: keyed(&movie, "com.apple.quicktime.location.ISO6709")
            .or_else(|| told(&movie, b"\xa9xyz"))
            .and_then(place),
        ..Facts::default()
    }))
}
