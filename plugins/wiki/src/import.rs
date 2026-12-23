use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::{Value, from_value, json};

use crate::access::Access;
use crate::comments::{self, Kept};
use crate::language::{pick, refuse};
use crate::pages::{self, Look, Place};
use crate::transfer::alone as settle;
use crate::word::{self, MOST_REMARKS, Outcome, Remark, Word};
use crate::{attachments, blocks, document, index, reader, shape, webpage};

const MOST_BYTES: u64 = 512 * 1024;
const MOST_WORD: u64 = 25 * 1024 * 1024;
const MOST_SAID: usize = 9_000;
const MOST_PERSON: usize = 100;
const MOST_TITLE: usize = 250;

pub fn title_of(name: &str, blocks: &mut Vec<Value>) -> String {
    let is_title = |node: &&Value| node["type"] == "heading" && node["attrs"]["level"] == 1;
    let heading = blocks.first().filter(is_title).map(document::text_of);
    let title = match heading.filter(|title| !title.trim().is_empty()) {
        Some(title) => {
            blocks.remove(0);
            title
        }
        None => name.to_owned(),
    };
    title.trim().chars().take(MOST_TITLE).collect()
}

fn unreadable(file: &Blob) -> Error {
    refuse(
        &format!(
            "{} is not a Word, text, Markdown or HTML file, or it is too large (Word 25 MB, others 512 KB)",
            file.name
        ),
        &format!(
            "{} ist keine Word-, Text-, Markdown- oder HTML-Datei oder zu groß (Word 25 MB, andere 512 KB)",
            file.name
        ),
    )
}

fn text_of(file: &Blob) -> Result<String> {
    if file.size > MOST_BYTES {
        return Err(unreadable(file));
    }
    let text = String::from_utf8(file.bytes()?).map_err(|_| unreadable(file))?;
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}

fn too_long(file: &Blob) -> Error {
    refuse(
        &format!(
            "{} is too long for one page. Split it into several files",
            file.name
        ),
        &format!(
            "{} ist zu lang für eine Seite. Teile die Datei auf",
            file.name
        ),
    )
}

fn word_of(file: &Blob) -> Result<Word> {
    if file.size > MOST_WORD {
        return Err(unreadable(file));
    }
    match word::read(file)? {
        Outcome::Read(found) => Ok(found),
        Outcome::TooLong => Err(too_long(file)),
        Outcome::Unreadable => Err(unreadable(file)),
    }
}

pub fn read(file: &Blob) -> Result<Word> {
    let name = file.name.to_lowercase();
    let ends = |known: &[&str]| known.iter().any(|end| name.ends_with(end));
    if ends(&[".docx"]) {
        return word_of(file);
    }
    let mut blocks = if ends(&[".html", ".htm"]) {
        webpage::read(&text_of(file)?).blocks
    } else if ends(&[".md", ".markdown", ".txt", ".csv"]) {
        reader::read(&text_of(file)?)
    } else {
        return Err(unreadable(file));
    };
    settle(&mut blocks);
    Ok(Word {
        blocks,
        pictures: Vec::new(),
        remarks: Vec::new(),
    })
}

fn day_of(told: &str) -> Option<Timestamp> {
    let told = told.trim_end_matches('Z');
    from_value(json!(format!("{told}Z"))).ok()
}

fn talked(access: &Access, (page, file): (Id, &Blob), remarks: &[Remark]) -> Result<()> {
    let mut made: Vec<Id> = Vec::new();
    for one in remarks.iter().take(MOST_REMARKS) {
        let mut left = MOST_SAID;
        let lines = one.lines.iter().map_while(|line| {
            let line: String = line.chars().take(left).collect();
            left -= line.chars().count();
            (!line.is_empty()).then(|| blocks::p(&line))
        });
        let kept = comments::keep(Kept {
            page,
            parent: one.parent.and_then(|at| made.get(at).copied()),
            importer: access.me(),
            origin: one.person.trim().chars().take(MOST_PERSON).collect(),
            body: blocks::document(lines.collect()),
            quote: &one.quote,
            is_resolved: one.is_resolved,
            at: day_of(&one.day),
        })?;
        made.push(kept);
    }
    let left = remarks.len().saturating_sub(MOST_REMARKS);
    if left > 0 {
        let en = format!("The file has {left} more comments. They were not brought in.");
        let de = format!("Die Datei hat {left} weitere Kommentare. Sie wurden nicht übernommen.");
        comments::keep(Kept {
            page,
            parent: None,
            importer: access.me(),
            origin: file.name.chars().take(MOST_PERSON).collect(),
            body: blocks::document(vec![blocks::p(pick(access.german(), &de, &en))]),
            quote: "",
            is_resolved: false,
            at: None,
        })?;
    }
    Ok(())
}

pub fn files(access: &Access, space: Id, files: &[Blob]) -> Result<Vec<Id>> {
    let place = Place {
        space,
        parent: None,
    };
    pages::require_place(access, place)?;
    let mut made = Vec::new();
    for file in files {
        let mut found = read(file)?;
        let stem = file.name.rsplit_once('.');
        let title = title_of(stem.map_or(&file.name, |(stem, _)| stem), &mut found.blocks);
        let doc = if found.blocks.is_empty() {
            document::blank()
        } else {
            blocks::document(found.blocks)
        };
        document::check(&doc).map_err(|_| too_long(file))?;
        if shape::fault(&doc).is_some() {
            return Err(too_long(file));
        }
        let look = Look {
            title: &title,
            emoji: "",
        };
        let page = pages::insert_published(access.me(), place, look, &doc)?;
        for picture in &found.pictures {
            attachments::keep(page, access.me(), picture)?;
        }
        talked(access, (page, file), &found.remarks)?;
        made.push(page);
    }
    index::refresh(&made)?;
    crate::live::tree_changed(space)?;
    Ok(made)
}
