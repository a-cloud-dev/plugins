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

use crate::entries::{self, Holds, MOST_ENTRIES, MOST_TEXT, MOST_TEXTS};
use crate::language::refuse;
use crate::marks;
use crate::paths;

const PIECE: usize = 512 * 1024;
const MOST_UNPACKED: u64 = 512 * 1024 * 1024;

pub struct Brought {
    pub files: Vec<(String, Holds)>,
    pub main: String,
    pub program: String,
    pub left_out: usize,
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
    way: ZipArchiveEntryWayfinder,
    is_deflated: bool,
    size: u64,
}

fn broken() -> Error {
    refuse(
        "This is not a zip file that can be read",
        "Das ist keine lesbare Zip-Datei",
    )
}

const POINTER: &[u8] = b"version https://git-lfs.github.com/spec/v1";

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

fn listed(archive: &ZipArchive<Disk>) -> Result<(Vec<Packed>, usize)> {
    let mut buffer = vec![0; RECOMMENDED_BUFFER_SIZE];
    let mut entries = archive.entries(&mut buffer);
    let mut found = Vec::new();
    let mut left_out = 0;
    let mut size = 0;
    while let Some(entry) = entries.next_entry().map_err(|_| broken())? {
        let path = path_of(&entry);
        if entry.is_dir() || paths::is_leaving(&path) {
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
        size += entry.uncompressed_size_hint();
        if found.len() >= MOST_ENTRIES || size > MOST_UNPACKED {
            return Err(refuse(
                "This is too large: at most 2,000 files and 512 MB unpacked",
                "Das ist zu groß: höchstens 2.000 Dateien und 512 MB entpackt",
            ));
        }
        found.push(Packed {
            path,
            way: entry.wayfinder(),
            is_deflated,
            size: entry.uncompressed_size_hint(),
        });
    }
    Ok((found, left_out))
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
    let (mut found, mut left_out) = listed(&archive)?;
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
        left_out,
    })
}

pub struct Marked {
    pub mark: String,
    pub is_pointer: bool,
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

    pub fn mark(&self, at: usize) -> Result<Marked> {
        let one = self.found.get(at).ok_or_else(Error::not_found)?;
        let mut is_pointer = false;
        let mut hash = marks::begin(one.size);
        let entry = self.archive.get_entry(one.way).map_err(|_| broken())?;
        let mut whole: Box<dyn Read> = if one.is_deflated {
            Box::new(entry.verifying_reader(DeflateDecoder::new(entry.reader())))
        } else {
            Box::new(entry.verifying_reader(entry.reader()))
        };
        let mut piece = vec![0; PIECE];
        let mut left = one.size;
        while left > 0 {
            let length = whole.read(&mut piece).map_err(|_| broken())?;
            if length == 0 {
                break;
            }
            if left == one.size {
                is_pointer = piece[..length].starts_with(POINTER);
            }
            marks::more(&mut hash, &piece[..length]);
            left = left.saturating_sub(length as u64);
        }
        Ok(Marked {
            mark: marks::end(hash),
            is_pointer,
        })
    }
}

pub fn from_zip(blob: Blob) -> Result<Brought> {
    let zip = open(blob)?;
    let mut room = MOST_TEXTS;
    let mut files = Vec::new();
    for (at, path) in zip.paths() {
        files.push((path.to_owned(), zip.holds(at, &mut room)?));
    }
    let (main, program) = started(&files);
    Ok(Brought {
        files,
        main,
        program,
        left_out: zip.left_out,
    })
}

fn says(text: &str, wanted: &str) -> bool {
    let plain = |line: &str| line.split('%').next().unwrap_or_default().contains(wanted);
    text.lines().any(plain)
}

pub fn started(files: &[(String, Holds)]) -> (String, String) {
    let texts = files.iter().filter_map(|(path, holds)| match holds {
        Holds::Text(text) if paths::ending(path) == "tex" => Some((path, text)),
        _ => None,
    });
    let mut mains: Vec<(&String, &String)> = texts
        .filter(|(_, text)| says(text, "\\documentclass"))
        .collect();
    mains.sort_by_key(|(path, text)| {
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        let is_pattern = folder.to_lowercase().contains("template");
        let is_whole = says(text, "\\begin{document}") || says(text, "\\input{");
        let depth = path.matches('/').count();
        (
            is_pattern,
            !is_whole,
            depth,
            *path != "main.tex",
            path.len(),
        )
    });
    let Some((path, text)) = mains.first() else {
        return (String::new(), "pdftex".to_owned());
    };
    ((*path).clone(), program_of(text, files).to_owned())
}

pub fn program_of(main: &str, files: &[(String, Holds)]) -> &'static str {
    let asked = main.lines().take(20).find_map(|line| {
        let line = line.trim_start_matches(['%', ' ']).to_lowercase();
        line.strip_prefix("!tex")
            .map(|rest| rest.contains("xelatex") || rest.contains("lualatex"))
    });
    let is_set = files.iter().any(|(path, holds)| match holds {
        Holds::Text(text) => {
            paths::name(path).ends_with("latexmkrc") && says(text, "$pdf_mode = 5")
        }
        _ => false,
    });
    let needs = [
        "{fontspec}",
        "{unicode-math}",
        "{polyglossia}",
        "{xeCJK}",
        "{mathspec}",
    ];
    let is_needed = needs.iter().any(|name| says(main, name));
    if asked.unwrap_or(is_set || is_needed) {
        "xetex"
    } else {
        "pdftex"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(path: &str, text: &str) -> (String, Holds) {
        (path.to_owned(), Holds::Text(text.to_owned()))
    }

    #[test]
    fn a_folder_of_templates_comes_last() {
        let whole = "\\documentclass{article}\n\\begin{document}";
        let files = [
            text("templates/a.tex", whole),
            text("reply/letter.tex", whole),
        ];
        assert_eq!(started(&files).0, "reply/letter.tex");
    }

    #[test]
    fn the_main_file_is_the_one_that_begins_a_document() {
        let files = [
            text("a.tex", "%\\documentclass{x}"),
            text("preamble.tex", "\\documentclass{book}"),
            text(
                "parts/thesis.tex",
                "\\documentclass{book}\n\\begin{document}",
            ),
        ];
        assert_eq!(
            started(&files),
            ("parts/thesis.tex".to_owned(), "pdftex".to_owned())
        );
    }

    #[test]
    fn fonts_of_the_system_ask_for_the_other_program() {
        let files = [text(
            "main.tex",
            "\\documentclass{article}\n\\usepackage{fontspec}\n\\begin{document}",
        )];
        assert_eq!(started(&files).1, "xetex");
        let files = [text(
            "main.tex",
            "% !TeX program = xelatex\n\\documentclass{article}\n\\begin{document}",
        )];
        assert_eq!(started(&files).1, "xetex");
    }

    #[test]
    fn one_folder_around_everything_is_taken_off() {
        assert_eq!(
            shared_folder(&["a/main.tex", "a/b/c.png"]),
            Some("a/".to_owned())
        );
        assert_eq!(shared_folder(&["main.tex", "a/c.png"]), None);
    }
}
