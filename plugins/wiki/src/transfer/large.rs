use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::to_value;
use crc32fast::Hasher;

use super::pack::{Pack, Piece, parts};

pub const LARGE: u64 = 16 * 1024 * 1024;
const ONE_STEP: u64 = 32 * 1024 * 1024;
const ONE_FILE: u64 = 200 * 1024 * 1024;

#[data]
#[derive(Clone, Default)]
#[serde(default)]
pub struct Progress {
    pub packed: usize,
    blob: String,
    read: u64,
    sum: u32,
    written: u64,
}

impl Progress {
    pub fn at(packed: usize) -> Self {
        Self {
            packed,
            ..Self::default()
        }
    }

    pub fn require(&self, blob: Option<&str>) -> Result<()> {
        if self.written > 0 && blob != Some(self.blob.as_str()) {
            return Err(Error::internal("the file is not there any more"));
        }
        Ok(())
    }

    pub fn save(self, item: Id) -> Result<()> {
        statement("UPDATE transfer_item SET more = $2 WHERE id = $1")
            .bind(item)
            .bind(Json(to_value(self).map_err(Error::internal)?))
            .execute()?;
        Ok(())
    }

    pub fn go_on(&mut self, pack: &mut Pack, name: &str, blob: &Blob) -> Result<bool> {
        if self.blob != blob.id {
            *self = Self::at(self.packed);
            self.blob.clone_from(&blob.id);
        }
        if self.read < blob.size {
            self.sum(blob)?;
            return Ok(false);
        }
        if self.written == 0 {
            pack.open(name, self.sum, u32::try_from(blob.size)?)?;
        }
        let length = ONE_STEP.min(blob.size - self.written);
        parts(blob, self.written, length, |part| pack.write(part))?;
        self.written += length;
        pack.goes_on = self.written < blob.size;
        Ok(!pack.goes_on)
    }

    fn sum(&mut self, blob: &Blob) -> Result<()> {
        let length = ONE_STEP.min(blob.size - self.read);
        let mut hasher = Hasher::new_with_initial_len(self.sum, self.read);
        parts(blob, self.read, length, |part| {
            hasher.update(part);
            Ok(())
        })?;
        self.sum = hasher.finalize();
        self.read += length;
        Ok(())
    }
}

pub fn fitting(pieces: &[Piece]) -> usize {
    let (mut size, mut group, mut end) = (0, 0, 0);
    for (at, piece) in pieces.iter().enumerate() {
        group += piece.body + piece.directory;
        if piece.goes_on {
            continue;
        }
        if end > 0 && size + group > ONE_FILE {
            break;
        }
        size += group;
        group = 0;
        end = at + 1;
    }
    end
}

pub fn unfinished(pieces: &mut Vec<Piece>) -> Vec<String> {
    let mut cut = Vec::new();
    while let Some(piece) = pieces.pop_if(|piece| piece.goes_on) {
        cut.push(piece.blob);
    }
    cut
}
