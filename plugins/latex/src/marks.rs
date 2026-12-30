use std::fmt::Write;

use acloud::blobs::Blob;
use acloud::prelude::*;
use sha1::{Digest, Sha1};

const PIECE: u32 = 512 * 1024;

pub fn begin(size: u64) -> Sha1 {
    let mut hash = Sha1::new();
    hash.update(format!("blob {size}\0"));
    hash
}

pub fn more(hash: &mut Sha1, bytes: &[u8]) {
    hash.update(bytes);
}

pub fn end(hash: Sha1) -> String {
    let mut mark = String::new();
    for byte in hash.finalize() {
        let _ = write!(mark, "{byte:02x}");
    }
    mark
}

pub fn of(bytes: &[u8]) -> String {
    let mut hash = begin(bytes.len() as u64);
    more(&mut hash, bytes);
    end(hash)
}

pub fn of_blob(blob: &Blob) -> Result<String> {
    let mut hash = begin(blob.size);
    let mut at = 0;
    while at < blob.size {
        let piece = blob.read(at, PIECE)?;
        if piece.is_empty() {
            break;
        }
        more(&mut hash, &piece);
        at += piece.len() as u64;
    }
    Ok(end(hash))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_is_the_one_git_gives() {
        assert_eq!(of(b""), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391");
        assert_eq!(of(b"hello\n"), "ce013625030ba8dba906f756967f9e9ca394464a");
    }
}
