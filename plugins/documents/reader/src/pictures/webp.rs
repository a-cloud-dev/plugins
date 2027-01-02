use std::io::Cursor;

use image_webp::{UpsamplingMethod, WebPDecoder};

use super::Drawn;
use crate::pdf::Trouble;
use crate::pdf::images::Grey;
use crate::pdf::packing::lit;

const MOST: u64 = 900_000;

pub fn is_sound(bytes: &[u8]) -> bool {
    WebPDecoder::new(Cursor::new(bytes)).is_ok()
}

pub fn drawn(bytes: &[u8]) -> Result<Drawn, Trouble> {
    let mut decoder = WebPDecoder::new(Cursor::new(bytes)).map_err(|_| Trouble::Damaged)?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MOST {
        return Err(Trouble::TooLarge);
    }
    decoder.set_lossy_upsampling(UpsamplingMethod::Simple);
    let channels = if decoder.has_alpha() { 4 } else { 3 };
    let size = decoder.output_buffer_size().ok_or(Trouble::TooLarge)?;
    let mut dots = vec![0; size];
    decoder
        .read_image(&mut dots)
        .map_err(|_| Trouble::Damaged)?;
    let grey = dots.chunks_exact(channels).map(|dot| lit(dot, channels));
    Ok(Drawn {
        grey: Grey::of(grey.collect(), width, height).ok_or(Trouble::Damaged)?,
        turn: 1,
    })
}
