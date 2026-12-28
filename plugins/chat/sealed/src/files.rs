use std::io::{Cursor, Read};

use matrix_sdk_crypto::{AttachmentDecryptor, AttachmentEncryptor, MediaEncryptionInfo};
use serde_json::Value;

use crate::engine::EngineError;

pub struct SealedFile {
    pub bytes: Vec<u8>,
    pub opens: Value,
}

pub fn seals(bytes: &[u8]) -> Result<SealedFile, EngineError> {
    let mut plain = Cursor::new(bytes);
    let mut seal = AttachmentEncryptor::new(&mut plain);
    let mut bytes = Vec::new();
    seal.read_to_end(&mut bytes).map_err(EngineError::of)?;
    let opens = serde_json::to_value(seal.finish()).map_err(EngineError::of)?;
    Ok(SealedFile { bytes, opens })
}

pub fn opens(bytes: &[u8], opens: Value) -> Result<Vec<u8>, EngineError> {
    let opens: MediaEncryptionInfo = serde_json::from_value(opens).map_err(EngineError::of)?;
    let mut sealed = Cursor::new(bytes);
    let mut open = AttachmentDecryptor::new(&mut sealed, opens).map_err(EngineError::of)?;
    let mut plain = Vec::new();
    open.read_to_end(&mut plain).map_err(EngineError::of)?;
    Ok(plain)
}
