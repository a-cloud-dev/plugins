use std::io::{self, Read, Seek, SeekFrom};

use acloud::Error;
use acloud::blobs::Blob;

const PIECE: u64 = 256 * 1024;

pub struct Content<'a> {
    blob: &'a Blob,
    at: u64,
    piece: Vec<u8>,
    start: u64,
    failed: Option<Error>,
}

impl<'a> Content<'a> {
    pub fn of(blob: &'a Blob) -> Self {
        Self {
            blob,
            at: 0,
            piece: Vec::new(),
            start: 0,
            failed: None,
        }
    }

    pub fn failure(&mut self) -> Option<Error> {
        self.failed.take()
    }

    fn held(&self) -> &[u8] {
        let skip = self
            .at
            .checked_sub(self.start)
            .and_then(|skip| usize::try_from(skip).ok());
        skip.and_then(|skip| self.piece.get(skip..))
            .unwrap_or_default()
    }

    fn load(&mut self) -> io::Result<()> {
        let left = self.blob.size.saturating_sub(self.at).min(PIECE);
        let length = u32::try_from(left).map_err(io::Error::other)?;
        self.piece = match self.blob.read(self.at, length) {
            Ok(piece) => piece,
            Err(error) => {
                let message = error.to_string();
                self.failed = Some(error);
                return Err(io::Error::other(message));
            }
        };
        self.start = self.at;
        Ok(())
    }
}

impl Read for Content<'_> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if self.at >= self.blob.size || buffer.is_empty() {
            return Ok(0);
        }
        if self.held().is_empty() {
            self.load()?;
        }
        let taken = self.held().read(buffer)?;
        self.at += taken as u64;
        Ok(taken)
    }
}

impl Seek for Content<'_> {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        let found = match to {
            SeekFrom::Start(at) => Some(at),
            SeekFrom::End(by) => self.blob.size.checked_add_signed(by),
            SeekFrom::Current(by) => self.at.checked_add_signed(by),
        };
        self.at = found.ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.at)
    }
}
