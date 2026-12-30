use super::{Drawn, Look, MOST_AT_ONCE};
use crate::pdf::Trouble;
use crate::pdf::images::{Grey, Jpeg, opened};
use crate::pictures::turned::noted;

fn turn(decoder: &Jpeg<'_>) -> u16 {
    decoder
        .exif()
        .and_then(|exif| noted(exif))
        .unwrap_or_default()
}

pub fn look(bytes: &[u8]) -> Option<Look> {
    let (decoder, width, height) = opened(bytes)?;
    Some(Look {
        width,
        height,
        turn: turn(&decoder),
    })
}

pub fn drawn(bytes: &[u8]) -> Result<Drawn, Trouble> {
    let (mut decoder, width, height) = opened(bytes).ok_or(Trouble::Damaged)?;
    let is_whole = decoder.buffers_all_coefficients().unwrap_or(true);
    if !is_whole || width * height > MOST_AT_ONCE {
        return Err(Trouble::TooLarge);
    }
    let turn = turn(&decoder);
    let dots = decoder.decode().map_err(|_| Trouble::Damaged)?;
    let size = u32::try_from(width).ok().zip(u32::try_from(height).ok());
    let grey = size.and_then(|(width, height)| Grey::of(dots, width, height));
    Ok(Drawn {
        grey: grey.ok_or(Trouble::Damaged)?,
        turn,
    })
}
