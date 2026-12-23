use std::cell::RefCell;
use std::io::{BufReader, Read};

use acloud::blobs::Blob;
use acloud::prelude::*;

use crate::transfer::{Archive, open_archive};
use crate::word::xml::{Step, local, stream, value};

const MOST_READ: u64 = 64 * 1024 * 1024;
const MOST_SHARED: usize = 400_000;
const MOST_PARTS: usize = 500;

pub const SHEETS: &str = ".xlsx";
pub const SLIDES: &str = ".pptx";
pub const OPEN: [&str; 3] = [".odt", ".ods", ".odp"];

#[derive(Default)]
struct Cell {
    kind: String,
    text: String,
    takes: bool,
}

fn walk(archive: &Archive, part: &str, take: impl FnMut(Step), goes_on: impl Fn() -> bool) {
    if let Some(found) = archive.stream(part) {
        stream(BufReader::new(found.take(MOST_READ)), take, goes_on);
    }
}

fn part_number(name: &str) -> usize {
    let digits: String = name.chars().filter(char::is_ascii_digit).collect();
    digits.parse().unwrap_or(usize::MAX)
}

fn parts<'a>(archive: &'a Archive, start: &str) -> Vec<&'a str> {
    let names = archive.names().into_iter();
    let mut found: Vec<&str> = names
        .filter(|name| {
            let rest = name.strip_prefix(start);
            rest.is_some_and(|rest| rest.ends_with(".xml") && !rest.contains('/'))
        })
        .collect();
    found.sort_by_key(|name| part_number(name));
    found.truncate(MOST_PARTS);
    found
}

fn told(archive: &Archive, part: &str, ends: &[&str], (text, most): (String, usize)) -> String {
    let text = RefCell::new(text);
    let takes = RefCell::new(false);
    walk(
        archive,
        part,
        |step| match step {
            Step::Opens(tag) if local(tag.name().as_ref()) == "t" => *takes.borrow_mut() = true,
            Step::Closes("t") => *takes.borrow_mut() = false,
            Step::Closes(name) if ends.contains(&name) => text.borrow_mut().push('\n'),
            Step::Says(words) if *takes.borrow() => text.borrow_mut().push_str(words),
            _ => {}
        },
        || text.borrow().len() < most,
    );
    text.into_inner()
}

fn shared(archive: &Archive) -> Vec<String> {
    let known = RefCell::new((vec![], String::new(), 0));
    let mut is_text = false;
    let mut is_reading_aid = false;
    walk(
        archive,
        "xl/sharedStrings.xml",
        |step| match step {
            Step::Opens(tag) => match local(tag.name().as_ref()) {
                "t" => is_text = !is_reading_aid,
                "rPh" => is_reading_aid = true,
                _ => {}
            },
            Step::Closes("t") => is_text = false,
            Step::Closes("rPh") => is_reading_aid = false,
            Step::Closes("si") => {
                let (all, one, _) = &mut *known.borrow_mut();
                all.push(std::mem::take(one));
            }
            Step::Says(words) if is_text => {
                let (_, one, length) = &mut *known.borrow_mut();
                one.push_str(words);
                *length += words.len();
            }
            _ => {}
        },
        || known.borrow().2 < MOST_SHARED,
    );
    known.into_inner().0
}

fn shown<'a>(cell: &'a Cell, shared: &'a [String]) -> &'a str {
    if cell.kind == "s" {
        let at = cell.text.trim().parse::<usize>().ok();
        return at.and_then(|at| shared.get(at)).map_or("", String::as_str);
    }
    cell.text.as_str()
}

fn sheet(
    archive: &Archive,
    part: &str,
    shared: &[String],
    (text, most): (String, usize),
) -> String {
    let text = RefCell::new(text);
    let mut cell = Cell::default();
    walk(
        archive,
        part,
        |step| match step {
            Step::Opens(tag) => match local(tag.name().as_ref()) {
                "c" => {
                    cell = Cell {
                        kind: value(tag, "t").unwrap_or_default(),
                        ..Cell::default()
                    }
                }
                "v" | "t" => cell.takes = true,
                _ => {}
            },
            Step::Closes("v" | "t") => cell.takes = false,
            Step::Closes("c") => {
                let mut text = text.borrow_mut();
                text.push_str(shown(&cell, shared));
                text.push(' ');
            }
            Step::Closes("row") => text.borrow_mut().push('\n'),
            Step::Says(words) if cell.takes => cell.text.push_str(words),
            _ => {}
        },
        || text.borrow().len() < most,
    );
    text.into_inner()
}

fn sheet_names(archive: &Archive) -> String {
    let mut names = String::new();
    walk(
        archive,
        "xl/workbook.xml",
        |step| {
            if let Step::Opens(tag) = step
                && local(tag.name().as_ref()) == "sheet"
            {
                names.push_str(&value(tag, "name").unwrap_or_default());
                names.push('\n');
            }
        },
        || true,
    );
    names
}

fn workbook(archive: &Archive, most: usize) -> String {
    let shared = shared(archive);
    parts(archive, "xl/worksheets/sheet")
        .into_iter()
        .fold(sheet_names(archive), |text, part| {
            sheet(archive, part, &shared, (text, most))
        })
}

fn slides(archive: &Archive, most: usize) -> String {
    ["ppt/slides/slide", "ppt/notesSlides/notesSlide"]
        .into_iter()
        .flat_map(|start| parts(archive, start))
        .fold(String::new(), |text, part| {
            told(archive, part, &["p"], (text, most))
        })
}

fn open_document(archive: &Archive, most: usize) -> String {
    let text = RefCell::new(String::new());
    let mut depth = 0_usize;
    walk(
        archive,
        "content.xml",
        |step| match step {
            Step::Opens(tag) => match local(tag.name().as_ref()) {
                "p" | "h" => depth += 1,
                "s" | "tab" | "line-break" => text.borrow_mut().push(' '),
                _ => {}
            },
            Step::Closes("p" | "h") => {
                depth = depth.saturating_sub(1);
                text.borrow_mut().push(' ');
            }
            Step::Closes("table-row") => text.borrow_mut().push('\n'),
            Step::Says(words) if depth > 0 => text.borrow_mut().push_str(words),
            _ => {}
        },
        || text.borrow().len() < most,
    );
    text.into_inner()
}

pub fn text(file: &Blob, most: usize) -> Result<Option<String>> {
    let name = file.name.to_lowercase();
    let read = if name.ends_with(SHEETS) {
        workbook
    } else if name.ends_with(SLIDES) {
        slides
    } else if OPEN.iter().any(|end| name.ends_with(end)) {
        open_document
    } else {
        return Ok(None);
    };
    let archive = open_archive(&file.id)?;
    Ok(Some(
        archive.map_or_else(String::new, |archive| read(&archive, most)),
    ))
}
