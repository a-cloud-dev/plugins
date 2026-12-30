use std::borrow::Cow;
use std::collections::BTreeMap;

use super::MOST_TEXT;
use super::looks::Looks;
use super::pack::{Pack, Seen, told, walk};
use crate::pdf::Trouble;

struct Sheet {
    name: String,
    file: String,
}

struct Book {
    sheets: Vec<Sheet>,
    is_later: bool,
}

fn book(pack: &mut Pack) -> Result<Book, Trouble> {
    let mut files = BTreeMap::new();
    walk(&pack.maybe("xl/_rels/workbook.xml.rels")?, |seen| {
        if let Seen::Open(b"Relationship", tag) = seen
            && let Some((id, file)) = told(tag, b"Id").zip(told(tag, b"Target"))
        {
            let file = match file.strip_prefix('/') {
                Some(file) => file.to_owned(),
                None => format!("xl/{file}"),
            };
            files.insert(id, file);
        }
    })?;
    let mut book = Book {
        sheets: Vec::new(),
        is_later: false,
    };
    walk(&pack.part("xl/workbook.xml")?, |seen| match seen {
        Seen::Open(b"sheet", tag) => {
            let file = told(tag, b"r:id").and_then(|id| files.remove(&id));
            let name = told(tag, b"name").unwrap_or_default();
            book.sheets.extend(file.map(|file| Sheet { name, file }));
        }
        Seen::Open(b"workbookPr", tag) => {
            let later = told(tag, b"date1904");
            book.is_later = matches!(later.as_deref(), Some("1" | "true"));
        }
        _ => {}
    })?;
    Ok(book)
}

fn shared(bytes: &[u8]) -> Result<Vec<String>, Trouble> {
    let (mut all, mut one) = (Vec::new(), String::new());
    let (mut is_word, mut is_hint) = (false, false);
    walk(bytes, |seen| match seen {
        Seen::Open(b"t", _) => is_word = !is_hint,
        Seen::Close(b"t") => is_word = false,
        Seen::Open(b"rPh", _) => is_hint = true,
        Seen::Close(b"rPh") => is_hint = false,
        Seen::Text(text) if is_word => one.push_str(text),
        Seen::Close(b"si") => all.push(std::mem::take(&mut one)),
        _ => {}
    })?;
    Ok(all)
}

#[derive(Default)]
struct Cell {
    sort: String,
    look: usize,
    held: String,
    is_held: bool,
}

struct Desk<'b> {
    shared: &'b [String],
    looks: &'b Looks,
    is_later: bool,
}

impl Desk<'_> {
    fn text<'c>(&'c self, cell: &'c Cell) -> Cow<'c, str> {
        match cell.sort.as_str() {
            "s" => {
                let known = cell.held.parse::<usize>().ok();
                let known = known.and_then(|at| self.shared.get(at));
                known.map_or("", String::as_str).into()
            }
            "b" | "e" => "".into(),
            "" | "n" => self
                .looks
                .shown(&cell.held, cell.look, self.is_later)
                .into(),
            _ => cell.held.as_str().into(),
        }
    }

    fn page(&self, bytes: &[u8], room: usize) -> Result<String, Trouble> {
        let (mut text, mut cell) = (String::new(), Cell::default());
        walk(bytes, |seen| match seen {
            Seen::Open(b"c", tag) => {
                let look = told(tag, b"s").and_then(|look| look.parse().ok());
                cell = Cell {
                    sort: told(tag, b"t").unwrap_or_default(),
                    look: look.unwrap_or_default(),
                    ..Cell::default()
                };
            }
            Seen::Open(b"v" | b"t", _) => cell.is_held = true,
            Seen::Close(b"v" | b"t") => cell.is_held = false,
            Seen::Text(part) if cell.is_held => cell.held.push_str(part),
            Seen::Close(b"c") => {
                let shown = self.text(&cell);
                if !shown.trim().is_empty() && text.len() + shown.len() < room {
                    text.push_str(shown.trim());
                    text.push('\t');
                }
            }
            Seen::Close(b"row") if text.ends_with('\t') => {
                text.pop();
                text.push('\n');
            }
            _ => {}
        })?;
        Ok(text)
    }
}

pub fn read(pack: &mut Pack) -> Result<Vec<String>, Trouble> {
    let book = book(pack)?;
    let looks = Looks::of(&pack.maybe("xl/styles.xml")?)?;
    let shared = shared(&pack.maybe("xl/sharedStrings.xml")?)?;
    let desk = Desk {
        shared: &shared,
        looks: &looks,
        is_later: book.is_later,
    };
    let (mut pages, mut room) = (Vec::new(), MOST_TEXT);
    for sheet in &book.sheets {
        let text = desk.page(&pack.maybe(&sheet.file)?, room)?;
        room = room.saturating_sub(text.len());
        if !text.is_empty() {
            pages.push(format!("{}\n{text}", sheet.name));
        }
    }
    Ok(pages)
}
