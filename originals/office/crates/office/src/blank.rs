use std::io::{Cursor, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use crate::error::{OfficeError, Result};

pub fn zip_parts(parts: &[(&str, &str)]) -> Result<Vec<u8>> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (name, body) in parts {
        writer
            .start_file(*name, options)
            .map_err(|error| OfficeError::Package(error.to_string()))?;
        writer.write_all(body.as_bytes())?;
    }
    let cursor = writer
        .finish()
        .map_err(|error| OfficeError::Package(error.to_string()))?;
    Ok(cursor.into_inner())
}
