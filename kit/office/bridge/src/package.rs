use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const LARGEST_PART: u64 = 256 * 1024 * 1024;

pub struct Package<'a> {
    parts: ZipArchive<Cursor<&'a [u8]>>,
}

impl<'a> Package<'a> {
    pub fn open(bytes: &'a [u8]) -> Option<Self> {
        let parts = ZipArchive::new(Cursor::new(bytes)).ok()?;
        Some(Self { parts })
    }

    pub fn names(&self) -> Vec<String> {
        self.parts
            .file_names()
            .filter_map(|name| Some(name.ok()?.into_owned()))
            .collect()
    }

    pub fn read(&mut self, name: &str) -> Option<Vec<u8>> {
        let part = self.parts.by_name(name).ok()?;
        let mut content = Vec::new();
        part.take(LARGEST_PART).read_to_end(&mut content).ok()?;
        Some(content)
    }

    pub fn with(mut self, changed: &BTreeMap<String, Vec<u8>>) -> Option<Vec<u8>> {
        let mut out = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for index in 0..self.parts.len() {
            let part = self.parts.by_index_raw(index).ok()?;
            let name = part.name().ok()?.into_owned();
            if let Some(content) = changed.get(&name) {
                out.start_file(name, options).ok()?;
                out.write_all(content).ok()?;
            } else {
                out.raw_copy_file(part).ok()?;
            }
        }
        for (name, content) in changed {
            if self.parts.by_name(name).is_err() {
                out.start_file(name.as_str(), options).ok()?;
                out.write_all(content).ok()?;
            }
        }
        Some(out.finish().ok()?.into_inner())
    }
}
