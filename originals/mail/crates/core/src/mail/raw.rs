use bytes::Bytes;

use super::Mail;
use crate::{Error, Result};

impl Mail {
    pub async fn raw(&self, blob: &str) -> Result<Bytes> {
        let path = self.files.blobs().path(blob)?;
        match tokio::fs::read(path).await {
            Ok(bytes) => Ok(Bytes::from(bytes)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Err(Error::NotFound),
            Err(error) => Err(error.into()),
        }
    }
}
