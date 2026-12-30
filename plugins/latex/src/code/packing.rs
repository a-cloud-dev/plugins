use std::collections::BTreeMap;
use std::fmt::{self, Display, Formatter};
use std::io::{self, Write};

use acloud::blobs::{self, Blob, Upload};
use acloud::prelude::*;
use acloud::serde::{Serialize, Serializer};
use acloud::serde_json;
use base64::Engine;
use base64::display::Base64Display;
use base64::engine::general_purpose::STANDARD;

const AT_ONCE: usize = 256 * 1024;
const PIECE: u32 = 192 * 1024;
const JSON: &str = "application/json";

pub type Fields<'a> = BTreeMap<&'a str, Part<'a>>;

pub enum Part<'a> {
    Word(&'a str),
    Flag(bool),
    Nothing,
    Encoded(&'a str),
    File(&'a Blob),
    All(Vec<Fields<'a>>),
    Words(Vec<&'a str>),
}

struct Encoded<'a>(&'a Blob);

impl Display for Encoded<'_> {
    fn fmt(&self, to: &mut Formatter<'_>) -> fmt::Result {
        let mut at = 0;
        while at < self.0.size {
            let piece = self.0.read(at, PIECE).map_err(|_| fmt::Error)?;
            if piece.is_empty() {
                return Err(fmt::Error);
            }
            at += piece.len() as u64;
            to.write_str(&STANDARD.encode(piece))?;
        }
        Ok(())
    }
}

impl Serialize for Part<'_> {
    fn serialize<S: Serializer>(&self, to: S) -> std::result::Result<S::Ok, S::Error> {
        match self {
            Self::Word(word) => to.serialize_str(word),
            Self::Flag(flag) => to.serialize_bool(*flag),
            Self::Nothing => to.serialize_unit(),
            Self::Encoded(text) => to.collect_str(&Base64Display::new(text.as_bytes(), &STANDARD)),
            Self::File(blob) => to.collect_str(&Encoded(blob)),
            Self::All(all) => all.serialize(to),
            Self::Words(words) => words.serialize(to),
        }
    }
}

pub enum Packed {
    Small(Vec<u8>),
    Large(Blob),
}

#[derive(Default)]
struct Packing {
    piece: Vec<u8>,
    upload: Option<Upload>,
}

impl Packing {
    fn move_on(&mut self) -> Result<()> {
        let mut upload = match self.upload.take() {
            Some(upload) => upload,
            None => blobs::create("sent", JSON)?,
        };
        upload.write(&self.piece)?;
        self.upload = Some(upload);
        self.piece.clear();
        Ok(())
    }
}

impl Write for Packing {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.piece.extend_from_slice(bytes);
        if self.piece.len() >= AT_ONCE {
            self.move_on()
                .map_err(|error| io::Error::other(error.to_string()))?;
        }
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

pub fn packed(fields: &Fields) -> Result<Packed> {
    let mut packing = Packing::default();
    serde_json::to_writer(&mut packing, fields)?;
    if packing.upload.is_none() {
        return Ok(Packed::Small(packing.piece));
    }
    packing.move_on()?;
    let upload = packing.upload.ok_or_else(Error::not_found)?;
    Ok(Packed::Large(upload.finish()?))
}
