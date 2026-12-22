use std::collections::{BTreeMap, HashSet};
use std::io::{Cursor, Read, Write};

use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::error::{OfficeError, Result};
use crate::limits::Limits;

pub struct Package {
    archive: ZipArchive<Cursor<Vec<u8>>>,
    order: Vec<String>,
    indexes: BTreeMap<String, usize>,
    replaced: BTreeMap<String, Vec<u8>>,
    removed: HashSet<String>,
    limits: Limits,
    unpacked: u64,
}

pub fn check_part_name(name: &str, limits: &Limits) -> Result<()> {
    let bad = name.is_empty()
        || name.len() > limits.max_name_bytes
        || name.starts_with('/')
        || name.contains('\\')
        || name.contains('\0')
        || name.contains(':')
        || name.chars().any(char::is_control)
        || name.split('/').any(|part| part == ".." || part == ".");
    if bad {
        return Err(OfficeError::Unsafe(format!("part name {name:?}")));
    }
    Ok(())
}

impl Package {
    pub fn open(bytes: Vec<u8>, limits: Limits) -> Result<Self> {
        if bytes.len() as u64 > limits.max_source_bytes {
            return Err(OfficeError::Limit("the file is too large".into()));
        }
        let mut archive = ZipArchive::new(Cursor::new(bytes))
            .map_err(|error| OfficeError::Package(error.to_string()))?;
        if archive.len() > limits.max_parts {
            return Err(OfficeError::Limit(format!(
                "more than {} parts",
                limits.max_parts
            )));
        }
        let mut order = Vec::new();
        let mut indexes = BTreeMap::new();
        let mut declared = 0u64;
        for index in 0..archive.len() {
            let entry = archive
                .by_index_raw(index)
                .map_err(|error| OfficeError::Package(error.to_string()))?;
            if entry.is_dir() {
                continue;
            }
            let name = entry
                .name()
                .map_err(|error| OfficeError::Package(error.to_string()))?
                .into_owned();
            check_part_name(&name, &limits)?;
            check_sizes(&name, &entry, &limits, &mut declared)?;
            if indexes.insert(name.clone(), index).is_some() {
                return Err(OfficeError::Unsafe(format!("duplicate part {name:?}")));
            }
            order.push(name);
        }
        Ok(Self {
            archive,
            order,
            indexes,
            replaced: BTreeMap::new(),
            removed: HashSet::new(),
            limits,
            unpacked: 0,
        })
    }

    pub fn names(&self) -> Vec<String> {
        let mut names: Vec<String> = self
            .order
            .iter()
            .filter(|name| !self.removed.contains(*name))
            .cloned()
            .collect();
        names.extend(
            self.replaced
                .keys()
                .filter(|name| !self.indexes.contains_key(*name))
                .cloned(),
        );
        names
    }

    pub fn contains(&self, name: &str) -> bool {
        !self.removed.contains(name)
            && (self.indexes.contains_key(name) || self.replaced.contains_key(name))
    }

    pub fn is_changed(&self, name: &str) -> bool {
        self.replaced.contains_key(name) || self.removed.contains(name)
    }

    pub fn read(&mut self, name: &str) -> Result<Vec<u8>> {
        if let Some(bytes) = self.replaced.get(name) {
            return Ok(bytes.clone());
        }
        if self.removed.contains(name) {
            return Err(OfficeError::Missing(name.to_owned()));
        }
        let index = *self
            .indexes
            .get(name)
            .ok_or_else(|| OfficeError::Missing(name.to_owned()))?;
        let cap = if name.ends_with(".xml") || name.ends_with(".rels") {
            self.limits.max_xml_bytes
        } else {
            self.limits.max_part_bytes
        };
        let mut entry = self
            .archive
            .by_index(index)
            .map_err(|error| OfficeError::Package(error.to_string()))?;
        let mut bytes = Vec::new();
        entry.by_ref().take(cap + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > cap {
            return Err(OfficeError::Limit(format!("part {name} is too large")));
        }
        self.unpacked += bytes.len() as u64;
        if self.unpacked > self.limits.max_unpacked_bytes {
            return Err(OfficeError::Limit("the unpacked size is too large".into()));
        }
        Ok(bytes)
    }

    pub fn read_text(&mut self, name: &str) -> Result<String> {
        String::from_utf8(self.read(name)?)
            .map_err(|_| OfficeError::Xml(format!("{name} is not UTF-8")))
    }

    pub fn set(&mut self, name: &str, bytes: Vec<u8>) -> Result<()> {
        check_part_name(name, &self.limits)?;
        self.removed.remove(name);
        self.replaced.insert(name.to_owned(), bytes);
        Ok(())
    }

    pub fn remove(&mut self, name: &str) {
        self.replaced.remove(name);
        self.removed.insert(name.to_owned());
    }

    pub fn write(&mut self) -> Result<Vec<u8>> {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        for name in self.order.clone() {
            if self.removed.contains(&name) {
                continue;
            }
            if let Some(bytes) = self.replaced.get(&name) {
                put(&mut writer, &name, bytes, options)?;
                continue;
            }
            let index = self.indexes[&name];
            let entry = self
                .archive
                .by_index_raw(index)
                .map_err(|error| OfficeError::Package(error.to_string()))?;
            writer
                .raw_copy_file(entry)
                .map_err(|error| OfficeError::Package(error.to_string()))?;
        }
        for (name, bytes) in &self.replaced {
            if !self.indexes.contains_key(name) {
                put(&mut writer, name, bytes, options)?;
            }
        }
        let cursor = writer
            .finish()
            .map_err(|error| OfficeError::Package(error.to_string()))?;
        Ok(cursor.into_inner())
    }
}

fn put(
    writer: &mut ZipWriter<Cursor<Vec<u8>>>,
    name: &str,
    bytes: &[u8],
    options: SimpleFileOptions,
) -> Result<()> {
    writer
        .start_file(name, options)
        .map_err(|error| OfficeError::Package(error.to_string()))?;
    writer.write_all(bytes)?;
    Ok(())
}

fn check_sizes(
    name: &str,
    entry: &zip::read::ZipFile<'_, Cursor<Vec<u8>>>,
    limits: &Limits,
    declared: &mut u64,
) -> Result<()> {
    if entry.size() > limits.max_part_bytes {
        return Err(OfficeError::Limit(format!("part {name} is too large")));
    }
    if entry.size() > 1024 * 1024
        && entry.size() / entry.compressed_size().max(1) > limits.max_ratio
    {
        return Err(OfficeError::Limit(format!(
            "part {name} is compressed suspiciously well"
        )));
    }
    *declared += entry.size();
    if *declared > limits.max_unpacked_bytes {
        return Err(OfficeError::Limit("the unpacked size is too large".into()));
    }
    Ok(())
}
