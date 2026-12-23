use std::io::Write;

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;
use flate2::write::ZlibEncoder;
use flate2::{Compression, Crc};

pub const NONE: &str = "none";
const WIDTH: usize = 1600;
const HEIGHT: usize = 240;
const WAVES: usize = 5;
const NAMED: [(&str, &str); 8] = [
    ("sky", "#3b82c4"),
    ("mint", "#2f9e77"),
    ("sand", "#c28b2c"),
    ("rose", "#c8506a"),
    ("plum", "#8256c2"),
    ("night", "#3f4b8c"),
    ("forest", "#3d7a45"),
    ("stone", "#6f7278"),
];

pub fn colour_of(name: &str) -> Option<&'static str> {
    let found = NAMED.iter().find(|(known, _)| *known == name)?;
    Some(found.1)
}

fn channels(colour: &str) -> Option<[u8; 3]> {
    let digits = colour.strip_prefix('#').filter(|rest| rest.len() == 6)?;
    let one = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
    Some([one(0)?, one(2)?, one(4)?])
}

fn shade(channel: u8, step: usize) -> u8 {
    let lighter = u32::try_from((WAVES - step) * 12).unwrap_or(0);
    let value = u32::from(channel);
    u8::try_from(value + (255 - value) * lighter / 100).unwrap_or(u8::MAX)
}

fn edges() -> Vec<[usize; WAVES]> {
    let edge = |x: usize, wave: usize| {
        let along = x as f64 / WIDTH as f64 * std::f64::consts::TAU;
        let order = wave as f64;
        let swing = (along * (0.7 + order * 0.25) + order * 1.9).sin() * 26.0
            + (along * (1.6 + order * 0.2) + order).sin() * 9.0;
        (30.0 + order * 42.0 + swing).max(0.0) as usize
    };
    let column = |x| std::array::from_fn(|wave| edge(x, wave));
    (0..WIDTH).map(column).collect()
}

fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], body: &[u8]) -> Result<()> {
    out.extend(u32::try_from(body.len())?.to_be_bytes());
    out.extend(kind);
    out.extend(body);
    let mut sum = Crc::new();
    sum.update(kind);
    sum.update(body);
    out.extend(sum.sum().to_be_bytes());
    Ok(())
}

pub fn draw(colour: &str) -> Result<Vec<u8>> {
    let base = channels(colour).ok_or_else(Error::not_found)?;
    let edges = edges();
    let mut packed = ZlibEncoder::new(Vec::new(), Compression::fast());
    let failed = |_| Error::internal("the cover could not be drawn");
    let mut line = vec![0; WIDTH + 1];
    for y in 0..HEIGHT {
        for (pixel, waves) in line.iter_mut().skip(1).zip(&edges) {
            let below = waves.iter().filter(|edge| **edge <= y).count();
            *pixel = u8::try_from(below)?;
        }
        packed.write_all(&line).map_err(failed)?;
    }
    let mut head = Vec::new();
    head.extend(u32::try_from(WIDTH)?.to_be_bytes());
    head.extend(u32::try_from(HEIGHT)?.to_be_bytes());
    head.extend([8, 3, 0, 0, 0]);
    let palette: Vec<u8> = (0..=WAVES)
        .flat_map(|step| base.map(|channel| shade(channel, step)))
        .collect();
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut out, b"IHDR", &head)?;
    chunk(&mut out, b"PLTE", &palette)?;
    chunk(&mut out, b"IDAT", &packed.finish().map_err(failed)?)?;
    chunk(&mut out, b"IEND", &[])?;
    Ok(out)
}

fn stored(colour: &str) -> Result<Option<String>> {
    let found: Option<(String,)> = statement("SELECT blob FROM cover_picture WHERE colour = $1")
        .bind(colour.to_owned())
        .one()?;
    Ok(found.map(|(blob,)| blob))
}

pub fn picture(colour: &str) -> Result<Blob> {
    if let Some(blob) = stored(colour)? {
        return blobs::get(&blob);
    }
    let made = blobs::store("cover.png", "image/png", &draw(colour)?)?;
    let is_first = statement(
        "INSERT INTO cover_picture (colour, blob) VALUES ($1, $2) ON CONFLICT DO NOTHING",
    )
    .bind(colour.to_owned())
    .bind(made.id.clone())
    .execute()?
        == 1;
    if is_first {
        made.keep()?;
        return Ok(made);
    }
    blobs::get(&stored(colour)?.ok_or_else(Error::not_found)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_named_cover_is_a_small_picture() {
        for (name, colour) in NAMED {
            assert_eq!(colour_of(name), Some(colour));
            let drawn = draw(colour).expect("it is drawn");
            assert!(drawn.starts_with(b"\x89PNG") && drawn.len() < 40_000);
        }
        assert!(draw("red").is_err() && draw("#12345é").is_err());
    }
}
