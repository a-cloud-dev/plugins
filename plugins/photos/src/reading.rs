use std::io::{BufRead, BufReader, Cursor, Read, Seek};

use acloud::prelude::*;
use exif::{Exif, In, Reader, Tag, Value};

use crate::{days, glance, kinds, movie};

const HEAD: u64 = 1024 * 1024;
const LONGEST_NAME: usize = 120;
const MOST_PIXELS: usize = 500_000_000;

#[derive(Debug, Default, PartialEq)]
pub struct Facts {
    pub taken: Option<i64>,
    pub width: i32,
    pub height: i32,
    pub seconds: i32,
    pub camera: String,
    pub lens: String,
    pub exposure: String,
    pub place: Option<(f64, f64)>,
    pub glance: Option<String>,
}

pub fn facts(media_type: &str, content: &mut (impl Read + Seek)) -> Result<Facts> {
    if kinds::is_video(media_type) {
        return movie::facts(content)?.ok_or_else(|| Error::invalid("this is no video"));
    }
    let mut head = Vec::new();
    content.by_ref().take(HEAD).read_to_end(&mut head)?;
    let mut facts = if media_type == "image/heic" {
        of_picture(&mut BufReader::new(content))?
    } else {
        of_picture(&mut Cursor::new(head.as_slice()))?
    };
    if !matches!(media_type, "image/heic" | "image/avif") && is_lying(&head) {
        std::mem::swap(&mut facts.width, &mut facts.height);
    }
    facts.glance = match media_type {
        "image/jpeg" => glance::from_head(&head),
        "image/heic" => glance::from_heic(&head),
        _ => None,
    };
    Ok(facts)
}

fn unreadable(error: impl std::fmt::Display) -> Error {
    Error::invalid(format!("this file cannot be read: {error}"))
}

fn is_lying(head: &[u8]) -> bool {
    let exif = described(&mut Cursor::new(head));
    let turned = exif.and_then(|exif| number(&exif, Tag::Orientation));
    turned.is_some_and(|turned| (5.0..=8.0).contains(&turned))
}

fn described(content: &mut (impl BufRead + Seek)) -> Option<Exif> {
    Reader::new()
        .continue_on_error(true)
        .read_from_container(content)
        .or_else(|error| error.distill_partial_result(|_| {}))
        .ok()
}

fn of_picture(content: &mut (impl BufRead + Seek)) -> Result<Facts> {
    content.rewind()?;
    let size = imagesize::reader_size(&mut *content).map_err(unreadable)?;
    content.rewind()?;
    let pixels = size.width.saturating_mul(size.height);
    if pixels == 0 || pixels > MOST_PIXELS {
        return Err(Error::invalid("this picture has a size nobody can show"));
    }
    let mut facts = Facts {
        width: i32::try_from(size.width).map_err(unreadable)?,
        height: i32::try_from(size.height).map_err(unreadable)?,
        ..Facts::default()
    };
    if let Some(exif) = described(content) {
        describe(&mut facts, &exif);
    }
    Ok(facts)
}

fn describe(facts: &mut Facts, exif: &Exif) {
    facts.taken = [Tag::DateTimeOriginal, Tag::DateTimeDigitized]
        .into_iter()
        .find_map(|tag| words(exif, tag).as_deref().and_then(days::parsed));
    facts.camera = camera(words(exif, Tag::Make), words(exif, Tag::Model));
    facts.lens = words(exif, Tag::LensModel).unwrap_or_default();
    facts.exposure = exposure(exif);
    facts.place = place(exif);
}

pub fn clean(words: &str) -> String {
    let kept: String = words
        .chars()
        .filter(|sign| !sign.is_control())
        .take(LONGEST_NAME)
        .collect();
    kept.trim().to_owned()
}

fn words(exif: &Exif, tag: Tag) -> Option<String> {
    match &exif.get_field(tag, In::PRIMARY)?.value {
        Value::Ascii(lines) => lines
            .first()
            .map(|line| clean(&String::from_utf8_lossy(line))),
        _ => None,
    }
}

fn numbers(exif: &Exif, tag: Tag) -> Vec<f64> {
    match exif.get_field(tag, In::PRIMARY).map(|field| &field.value) {
        Some(Value::Rational(all)) => all.iter().map(|ratio| ratio.to_f64()).collect(),
        Some(Value::Short(all)) => all.iter().map(|number| f64::from(*number)).collect(),
        Some(Value::Long(all)) => all.iter().map(|number| f64::from(*number)).collect(),
        _ => Vec::new(),
    }
}

fn number(exif: &Exif, tag: Tag) -> Option<f64> {
    let first = numbers(exif, tag).first().copied()?;
    (first.is_finite() && first > 0.0).then_some(first)
}

fn camera(make: Option<String>, model: Option<String>) -> String {
    let (make, model) = (make.unwrap_or_default(), model.unwrap_or_default());
    let maker = make.split_whitespace().next().unwrap_or_default();
    if model.to_lowercase().starts_with(&maker.to_lowercase()) {
        model
    } else {
        format!("{maker} {model}").trim().to_owned()
    }
}

fn exposure(exif: &Exif) -> String {
    let time = number(exif, Tag::ExposureTime).map(|time| {
        if time < 0.5 {
            format!("1/{:.0} s", 1.0 / time)
        } else {
            format!("{time:.1} s")
        }
    });
    let opening = number(exif, Tag::FNumber).map(|opening| format!("f/{opening:.1}"));
    let speed = number(exif, Tag::PhotographicSensitivity).map(|speed| format!("ISO {speed:.0}"));
    let length = number(exif, Tag::FocalLength).map(|length| format!("{length:.0} mm"));
    let parts: Vec<String> = [time, opening, speed, length]
        .into_iter()
        .flatten()
        .collect();
    parts.join(" · ")
}

fn degrees(exif: &Exif, tag: Tag, side: Tag, below: &str) -> Option<f64> {
    let parts = numbers(exif, tag);
    let [whole, minutes, seconds] = parts[..] else {
        return None;
    };
    let angle = whole + minutes / 60.0 + seconds / 3600.0;
    let is_below = words(exif, side).is_some_and(|side| side == below);
    angle
        .is_finite()
        .then_some(if is_below { -angle } else { angle })
}

fn place(exif: &Exif) -> Option<(f64, f64)> {
    let latitude = degrees(exif, Tag::GPSLatitude, Tag::GPSLatitudeRef, "S")?;
    let longitude = degrees(exif, Tag::GPSLongitude, Tag::GPSLongitudeRef, "W")?;
    let is_sane =
        latitude.abs() <= 90.0 && longitude.abs() <= 180.0 && (latitude, longitude) != (0.0, 0.0);
    is_sane.then_some((latitude, longitude))
}

#[cfg(test)]
#[path = "reading_tests.rs"]
mod tests;
