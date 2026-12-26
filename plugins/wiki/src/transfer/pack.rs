use std::io::Write;

use acloud::blobs::{self, Blob, Upload};
use acloud::prelude::*;
use flate2::write::DeflateEncoder;
use flate2::{Compression, Crc};

const BUFFER: usize = 256 * 1024;
const COPY: u32 = 512 * 1024;
const LOCAL: u32 = 0x0403_4b50;
const CENTRAL: u32 = 0x0201_4b50;
const END: u32 = 0x0605_4b50;
const CENTRAL_HEAD: usize = 46;
const OFFSET_AT: usize = 42;

#[data]
#[derive(Clone, Default)]
pub struct Piece {
    pub blob: String,
    pub body: u64,
    pub directory: u64,
    pub count: u32,
    #[serde(default)]
    pub goes_on: bool,
}

pub struct Pack {
    upload: Upload,
    held: Vec<u8>,
    written: u64,
    directory: Vec<u8>,
    count: u32,
    stamp: (u16, u16),
    pub goes_on: bool,
}

fn stamp(now: &str) -> (u16, u16) {
    let number = |from: usize, to: usize| {
        now.get(from..to)
            .and_then(|part| part.parse::<u16>().ok())
            .unwrap_or(0)
    };
    let day = (number(0, 4).saturating_sub(1980) << 9) | (number(5, 7) << 5) | number(8, 10);
    let time = (number(11, 13) << 11) | (number(14, 16) << 5) | (number(17, 19) / 2);
    (time, day)
}

fn failed(_: std::io::Error) -> Error {
    Error::internal("the text could not be packed")
}

pub fn parts(
    blob: &Blob,
    start: u64,
    length: u64,
    mut take: impl FnMut(&[u8]) -> Result<()>,
) -> Result<()> {
    let mut at = 0;
    while at < length {
        let wanted = u32::try_from((length - at).min(u64::from(COPY)))?;
        let part = blob.read(start + at, wanted)?;
        if part.is_empty() {
            return Err(Error::internal("a file is shorter than it says"));
        }
        take(&part)?;
        at += part.len() as u64;
    }
    Ok(())
}

impl Pack {
    pub fn new() -> Result<Self> {
        Self::named("piece", "application/octet-stream")
    }

    pub fn named(name: &str, kind: &str) -> Result<Self> {
        Ok(Self {
            upload: blobs::create(name, kind)?,
            held: Vec::new(),
            written: 0,
            directory: Vec::new(),
            count: 0,
            stamp: stamp(&Timestamp::now().to_string()),
            goes_on: false,
        })
    }

    pub fn write(&mut self, bytes: &[u8]) -> Result<()> {
        self.held.extend_from_slice(bytes);
        self.written += bytes.len() as u64;
        if self.held.len() >= BUFFER {
            self.upload.write(&std::mem::take(&mut self.held))?;
        }
        Ok(())
    }

    pub fn text(&mut self, name: &str, text: &str) -> Result<()> {
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(text.as_bytes()).map_err(failed)?;
        let packed = encoder.finish().map_err(failed)?;
        let mut crc = Crc::new();
        crc.update(text.as_bytes());
        let sizes = (u32::try_from(packed.len())?, u32::try_from(text.len())?);
        self.head(name, (8, crc.sum()), sizes)?;
        self.write(&packed)
    }

    pub fn file(&mut self, name: &str, blob: &Blob) -> Result<()> {
        let mut crc = Crc::new();
        parts(blob, 0, blob.size, |part| {
            crc.update(part);
            Ok(())
        })?;
        self.open(name, crc.sum(), u32::try_from(blob.size)?)?;
        parts(blob, 0, blob.size, |part| self.write(part))
    }

    pub fn open(&mut self, name: &str, crc: u32, size: u32) -> Result<()> {
        self.head(name, (0, crc), (size, size))
    }

    fn head(
        &mut self,
        name: &str,
        (method, crc): (u16, u32),
        (packed, size): (u32, u32),
    ) -> Result<()> {
        let offset = u32::try_from(self.written)?;
        let mut shared = Vec::with_capacity(26);
        for part in [20, 0x0800, method, self.stamp.0, self.stamp.1] {
            shared.extend(part.to_le_bytes());
        }
        for part in [crc, packed, size] {
            shared.extend(part.to_le_bytes());
        }
        shared.extend(u16::try_from(name.len())?.to_le_bytes());
        shared.extend([0, 0]);
        self.write(&LOCAL.to_le_bytes())?;
        self.write(&shared)?;
        self.write(name.as_bytes())?;
        self.directory.extend(CENTRAL.to_le_bytes());
        self.directory.extend(20u16.to_le_bytes());
        self.directory.extend(shared);
        self.directory.extend([0; 10]);
        self.directory.extend(offset.to_le_bytes());
        self.directory.extend(name.as_bytes());
        self.count += 1;
        Ok(())
    }

    pub fn size(&self) -> u64 {
        self.written
    }

    pub fn finish(mut self) -> Result<Piece> {
        let body = self.written;
        let directory = std::mem::take(&mut self.directory);
        self.write(&directory)?;
        self.upload.write(&self.held)?;
        let blob = self.upload.finish()?;
        blob.keep()?;
        Ok(Piece {
            blob: blob.id,
            body,
            directory: directory.len() as u64,
            count: self.count,
            goes_on: self.goes_on,
        })
    }

    pub fn close(mut self) -> Result<Blob> {
        let start = self.written;
        let directory = std::mem::take(&mut self.directory);
        self.write(&directory)?;
        self.write(&end(self.count, directory.len(), start)?)?;
        self.upload.write(&self.held)?;
        self.upload.finish()
    }
}

fn end(count: u32, directory: usize, start: u64) -> Result<Vec<u8>> {
    let count = u16::try_from(count)?;
    let mut end = END.to_le_bytes().to_vec();
    end.extend([0; 4]);
    end.extend(count.to_le_bytes());
    end.extend(count.to_le_bytes());
    end.extend(u32::try_from(directory)?.to_le_bytes());
    end.extend(u32::try_from(start)?.to_le_bytes());
    end.extend([0, 0]);
    Ok(end)
}

fn shifted(mut directory: Vec<u8>, by: u32) -> Option<Vec<u8>> {
    let mut at = 0;
    while at < directory.len() {
        let name = directory.get(at + 28..at + 30)?;
        let length = usize::from(u16::from_le_bytes(name.try_into().ok()?));
        let field = directory.get_mut(at + OFFSET_AT..at + CENTRAL_HEAD)?;
        let offset = u32::from_le_bytes((&*field).try_into().ok()?) + by;
        field.copy_from_slice(&offset.to_le_bytes());
        at += CENTRAL_HEAD + length;
    }
    Some(directory)
}

pub fn join(name: &str, pieces: &[Piece]) -> Result<Blob> {
    let mut upload = blobs::create(name, "application/zip")?;
    let mut directory = Vec::new();
    let mut start: u64 = 0;
    for piece in pieces {
        let blob = blobs::get(&piece.blob)?;
        parts(&blob, 0, piece.body, |part| upload.write(part))?;
        let mut tail = Vec::new();
        parts(&blob, piece.body, piece.directory, |part| {
            tail.extend_from_slice(part);
            Ok(())
        })?;
        let moved = shifted(tail, u32::try_from(start)?);
        directory.extend(moved.ok_or_else(|| Error::internal("a piece is broken"))?);
        start += piece.body;
    }
    upload.write(&directory)?;
    let count = pieces.iter().map(|piece| piece.count).sum::<u32>();
    upload.write(&end(count, directory.len(), start)?)?;
    upload.finish()
}
