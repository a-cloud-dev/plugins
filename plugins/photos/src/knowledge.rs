use acloud::package;
use acloud::prelude::*;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

pub const FINDER: &str = "finder.bin";
pub const KNOWER: &str = "knower.bin";
pub const PIECE: u32 = 700 * 1024;

pub fn piece(name: &str, number: u64) -> Result<String> {
    let bytes = package::read(name, number * u64::from(PIECE), PIECE)?;
    Ok(STANDARD.encode(bytes))
}
