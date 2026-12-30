use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io::{self, Read};

use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use flate2::read::DeflateDecoder;
use oem_cp::code_table::DECODING_TABLE_CP437;
use oem_cp::decode_string_complete_table;
use rawzip::{
    CompressionMethod, RECOMMENDED_BUFFER_SIZE, ReaderAt, ZipArchive, ZipArchiveEntryWayfinder,
    ZipFileHeaderRecord, ZipLocator,
};

use crate::beginning::started;
use crate::effort::{self, Effort, Kind};
use crate::entries::{self, Holds, MOST_ENTRIES, MOST_TEXT, MOST_TEXTS};
use crate::language::refuse;
use crate::paths;

const PIECE: usize = 512 * 1024;
const MOST_UNPACKED: u64 = 512 * 1024 * 1024;
const ATTRIBUTES: &str = ".gitattributes";
const MOST_ATTRIBUTES: u64 = 64 * 1024;
const SMALL: u64 = 1024;

pub struct Brought {
    pub files: Vec<(String, Holds)>,
    pub main: String,
    pub program: String,
    pub left_out: usize,
    pub waits: bool,
}

struct Disk {
    blob: Blob,
    held: RefCell<(u64, Vec<u8>)>,
}

impl ReaderAt for Disk {
    fn read_at(&self, buffer: &mut [u8], at: u64) -> io::Result<usize> {
        let mut held = self.held.borrow_mut();
        if at < held.0 || at >= held.0 + held.1.len() as u64 {
            let piece = self.blob.read(at, PIECE as u32);
            let piece = piece.map_err(|error| io::Error::other(error.message().to_owned()))?;
            *held = (at, piece);
        }
        let from = usize::try_from(at - held.0).unwrap_or(usize::MAX);
        let rest = held.1.get(from..).unwrap_or_default();
        let length = rest.len().min(buffer.len());
        buffer[..length].copy_from_slice(&rest[..length]);
        Ok(length)
    }
}

struct Packed {
    path: String,
    order: usize,
    way: ZipArchiveEntryWayfinder,
    is_deflated: bool,
    packed: u64,
    size: u64,
}

fn broken() -> Error {
    refuse(
        "This is not a zip file that can be read",
        "Das ist keine lesbare Zip-Datei",
    )
}

fn unpacked(from: &mut impl Read, one: &Packed, room: &mut i64) -> Result<Holds> {
    let (name, size) = (paths::name(&one.path), one.size);
    let is_small = size <= MOST_TEXT as u64 && i64::try_from(size)? <= *room;
    if paths::may_be_text(name) && is_small {
        let mut bytes = Vec::new();
        from.read_to_end(&mut bytes).map_err(|_| broken())?;
        if let Some(text) = entries::readable(&bytes) {
            *room -= i64::try_from(text.len())?;
            return Ok(Holds::Text(text));
        }
        return Ok(Holds::File(blobs::store(name, media_type(name), &bytes)?));
    }
    let mut upload = blobs::create(name, media_type(name))?;
    let mut piece = vec![0; PIECE];
    loop {
        let length = from.read(&mut piece).map_err(|_| broken())?;
        if length == 0 {
            return Ok(Holds::File(upload.finish()?));
        }
        upload.write(&piece[..length])?;
    }
}

pub fn media_type(name: &str) -> &'static str {
    match paths::ending(name).as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

fn shared_folder(paths: &[&str]) -> Option<String> {
    let first = paths.first()?.split_once('/')?.0.to_owned();
    let start = format!("{first}/");
    paths
        .iter()
        .all(|path| path.starts_with(&start))
        .then_some(start)
}

fn path_of(entry: &ZipFileHeaderRecord) -> String {
    let path = entry.file_path();
    let bytes = path.as_bytes();
    let text = std::str::from_utf8(bytes).map(str::to_owned);
    let text = text.unwrap_or_else(|_| decode_string_complete_table(bytes, &DECODING_TABLE_CP437));
    text.replace('\\', "/")
}

struct Listed {
    found: Vec<Packed>,
    left_out: usize,
    attributes: Option<Packed>,
}

fn listed(archive: &ZipArchive<Disk>) -> Result<Listed> {
    let mut buffer = vec![0; RECOMMENDED_BUFFER_SIZE];
    let mut entries = archive.entries(&mut buffer);
    let mut found = Vec::new();
    let mut left_out = 0;
    let mut size = 0;
    let mut attributes = None;
    let mut next = 0;
    while let Some(entry) = entries.next_entry().map_err(|_| broken())? {
        let path = path_of(&entry);
        let order = next;
        next += 1;
        let is_told = path
            .split_once('/')
            .is_some_and(|(_, rest)| rest == ATTRIBUTES);
        if entry.is_dir() || (paths::is_leaving(&path) && !is_told) {
            continue;
        }
        let method = entry.compression_method();
        let is_deflated = method == CompressionMethod::DEFLATE;
        let is_known = is_deflated || method == CompressionMethod::STORE;
        let is_plain = is_known && !entry.flags().is_encrypted() && !entry.mode().is_symlink();
        if !is_plain || path.starts_with('/') || paths::clean(&path).is_err() {
            left_out += 1;
            continue;
        }
        let one = Packed {
            path,
            order,
            way: entry.wayfinder(),
            is_deflated,
            packed: entry.compressed_size_hint(),
            size: entry.uncompressed_size_hint(),
        };
        if is_told {
            attributes = Some(one);
            continue;
        }
        size += one.size;
        if found.len() >= MOST_ENTRIES || size > MOST_UNPACKED {
            return Err(refuse(
                "This is too large: at most 2,000 files and 512 MB unpacked",
                "Das ist zu groß: höchstens 2.000 Dateien und 512 MB entpackt",
            ));
        }
        found.push(one);
    }
    Ok(Listed {
        found,
        left_out,
        attributes,
    })
}

fn opened(archive: &ZipArchive<Disk>, one: &Packed, room: &mut i64) -> Result<Holds> {
    let entry = archive.get_entry(one.way).map_err(|_| broken())?;
    let most = one.size;
    if one.is_deflated {
        let mut whole = entry.verifying_reader(DeflateDecoder::new(entry.reader()));
        return unpacked(&mut whole.by_ref().take(most), one, room);
    }
    let mut whole = entry.verifying_reader(entry.reader());
    unpacked(&mut whole.by_ref().take(most), one, room)
}

pub struct Opened {
    archive: ZipArchive<Disk>,
    found: Vec<Packed>,
    attributes: Option<Packed>,
    pub left_out: usize,
}

pub fn open(blob: Blob) -> Result<Opened> {
    let size = blob.size;
    let disk = Disk {
        blob,
        held: RefCell::new((0, Vec::new())),
    };
    let mut buffer = vec![0; RECOMMENDED_BUFFER_SIZE];
    let locator = ZipLocator::new();
    let archive = locator.locate_in_reader(disk, &mut buffer, size);
    let archive = archive.map_err(|_| broken())?;
    let Listed {
        mut found,
        mut left_out,
        attributes,
    } = listed(&archive)?;
    let all: Vec<&str> = found.iter().map(|one| one.path.as_str()).collect();
    let above = shared_folder(&all).unwrap_or_default();
    let mut seen = BTreeSet::new();
    let count = found.len();
    found.retain_mut(|one| {
        if let Some(inner) = one.path.strip_prefix(&above) {
            one.path = inner.to_owned();
        }
        seen.insert(one.path.to_lowercase())
    });
    left_out += count - found.len();
    Ok(Opened {
        archive,
        found,
        attributes,
        left_out,
    })
}

impl Opened {
    pub fn paths(&self) -> impl Iterator<Item = (usize, &str)> {
        let paths = self.found.iter().map(|one| one.path.as_str());
        paths.enumerate()
    }

    pub fn holds(&self, at: usize, room: &mut i64) -> Result<Holds> {
        let one = self.found.get(at).ok_or_else(Error::not_found)?;
        opened(&self.archive, one, room)
    }

    pub fn may_be_text(&self, at: usize) -> bool {
        self.found.get(at).is_some_and(|one| {
            one.size <= MOST_TEXT as u64 && paths::may_be_text(paths::name(&one.path))
        })
    }

    pub fn size(&self, at: usize) -> u64 {
        self.found.get(at).map_or(0, |one| one.size)
    }

    pub fn order(&self, at: usize) -> usize {
        self.found.get(at).map_or(0, |one| one.order)
    }

    pub fn cost(&self, at: usize) -> u64 {
        let Some(one) = self.found.get(at) else {
            return 0;
        };
        let kind = match (self.may_be_text(at), one.is_deflated) {
            (true, _) => Kind::Text,
            (false, true) => Kind::Packed(one.packed),
            (false, false) => Kind::Plain,
        };
        effort::of(one.size, &kind)
    }

    pub fn small(&self, at: usize) -> Result<String> {
        self.start_of(self.found.get(at).filter(|one| one.size <= SMALL))
    }

    pub fn attributes(&self) -> Result<String> {
        let told = self.attributes.as_ref();
        self.start_of(told.filter(|one| one.size <= MOST_ATTRIBUTES))
    }

    fn start_of(&self, one: Option<&Packed>) -> Result<String> {
        let mut room = i64::try_from(MOST_ATTRIBUTES)?;
        let Some(one) = one else {
            return Ok(String::new());
        };
        let plain = Packed {
            path: "text".to_owned(),
            ..*one
        };
        match opened(&self.archive, &plain, &mut room)? {
            Holds::Text(text) => Ok(text),
            Holds::File(blob) => blobs::release(&blob.id).map(|()| String::new()),
            _ => Ok(String::new()),
        }
    }
}

pub fn from_zip(zip: &Opened) -> Result<Brought> {
    let mut room = MOST_TEXTS;
    let mut effort = Effort::whole();
    let mut order: Vec<(usize, &str)> = zip.paths().collect();
    order.sort_by_key(|(at, _)| (!zip.may_be_text(*at), zip.cost(*at)));
    let mut files = Vec::new();
    let count = order.len();
    for (at, path) in order {
        if effort.spend(zip.cost(at)) {
            files.push((path.to_owned(), zip.holds(at, &mut room)?));
        }
    }
    let (main, program) = started(&files);
    Ok(Brought {
        waits: files.len() < count,
        files,
        main,
        program,
        left_out: zip.left_out,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_folder_around_everything_is_taken_off() {
        assert_eq!(
            shared_folder(&["a/main.tex", "a/b/c.png"]),
            Some("a/".to_owned())
        );
        assert_eq!(shared_folder(&["main.tex", "a/c.png"]), None);
    }
}
