use std::io::BufRead;

use acloud::ErrorKind;
use acloud::blobs::{self, Blob};
use acloud::files::{self, Entry};
use acloud::prelude::*;

use crate::language::refuse;
use crate::mailbox;

const AT_ONCE: usize = 20;
const NAMES_TRIED: u32 = 20;
const LONGEST_NAME: usize = 120;

#[data]
pub struct KeptFiles {
    pub count: usize,
    pub name: String,
    pub folder: String,
    pub way: String,
}

#[data]
pub struct ChosenFile {
    pub id: String,
    pub name: String,
    pub way: String,
}

fn encoded(text: &str) -> String {
    let written = |byte: u8| match byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
        true => char::from(byte).to_string(),
        false => format!("%{byte:02X}"),
    };
    text.bytes().map(written).collect()
}

fn way(entry: &Entry) -> Result<String> {
    let cloud = acloud::cloud_address()?;
    Ok(match (cloud.starts_with("https://"), entry.is_folder()) {
        (false, _) => String::new(),
        (true, true) => format!("{cloud}/files/folders/{}", entry.id),
        (true, false) => format!(
            "{cloud}/files/search?q={}&open={}",
            encoded(&entry.name),
            entry.id
        ),
    })
}

fn is_out_of_reach(error: &Error) -> bool {
    matches!(error.kind(), ErrorKind::NotFound | ErrorKind::Denied)
}

pub fn choose(id: &str) -> Result<ChosenFile> {
    let entry = files::get(id)?;
    if entry.is_folder() {
        return Err(Error::not_found());
    }
    Ok(ChosenFile {
        way: way(&entry)?,
        id: entry.id,
        name: entry.name,
    })
}

fn title(subject: &str) -> String {
    let plain = subject.replace(|c: char| c.is_control() || "/\\:*?\"<>|".contains(c), " ");
    let words: Vec<&str> = plain.split_whitespace().collect();
    let short: String = words.join(" ").chars().take(LONGEST_NAME).collect();
    match short.trim_matches(['.', ' ']) {
        "" => "mail.eml".to_owned(),
        name => format!("{name}.eml"),
    }
}

fn whole(message: &str) -> Result<Blob> {
    let subject = mailbox::letter(message)?.head.subject;
    let source = mailbox::source(message)?;
    let mut reader = source.reader();
    let mut copy = blobs::create(&title(&subject), "message/rfc822")?;
    loop {
        let part = reader.fill_buf()?;
        let length = part.len();
        if length == 0 {
            return copy.finish();
        }
        copy.write(part)?;
        reader.consume(length);
    }
}

fn numbered(name: &str, number: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, end)) if !stem.is_empty() => format!("{stem} ({number}).{end}"),
        _ => format!("{name} ({number})"),
    }
}

fn put(folder: &Entry, file: &Blob) -> Result<Entry> {
    let mut free = file.name.clone();
    for number in 2..=NAMES_TRIED {
        match files::create(&folder.id, &free, file) {
            Err(error) if error.kind() == ErrorKind::Conflict => {
                free = numbered(&file.name, number);
            }
            made => return made,
        }
    }
    files::create(&folder.id, &free, file)
}

fn no_folder() -> Error {
    refuse(
        "This folder is no longer there. Choose another one.",
        "Diesen Ordner gibt es nicht mehr. Wähle einen anderen.",
    )
}

fn usable(folder: &str) -> Result<Entry> {
    match files::get(folder) {
        Ok(found) if found.is_folder() => Ok(found),
        Err(error) if !is_out_of_reach(&error) => Err(error),
        _ => Err(no_folder()),
    }
}

fn all(message: &str, wanted: &[u32], into: &Entry) -> Result<Vec<Entry>> {
    if wanted.is_empty() {
        return Ok(vec![put(into, &whole(message)?)?]);
    }
    let mut made = Vec::new();
    for index in wanted {
        match mailbox::part(message, *index).and_then(|file| put(into, &file)) {
            Ok(entry) => made.push(entry),
            Err(error) if made.is_empty() => return Err(error),
            Err(error) => {
                acloud::log::warn!("only {} files were saved: {error}", made.len());
                break;
            }
        }
    }
    Ok(made)
}

pub fn keep(message: &str, wanted: &[u32], folder: &str) -> Result<KeptFiles> {
    if wanted.len() > AT_ONCE {
        return Err(Error::invalid("too many files at once"));
    }
    let into = usable(folder)?;
    let made = all(message, wanted, &into)?;
    let first = made.first().ok_or_else(Error::not_found)?;
    Ok(KeptFiles {
        count: made.len(),
        name: first.name.clone(),
        way: way(if made.len() == 1 { first } else { &into })?,
        folder: into.name,
    })
}

#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data};
    use acloud::prelude::*;

    use crate::inputs::{ChosenInput, KeepInput};
    use crate::owner::Whose;

    #[post("/keep")]
    fn keep(whose: Query<Whose>, input: Json<KeepInput>) -> Result<Answer> {
        let _owner = whose.owner()?;
        data(&super::keep(&input.message, &input.files, &input.folder)?)
    }

    #[post("/files/chosen")]
    fn choose(input: Json<ChosenInput>) -> Result<Answer> {
        data(&super::choose(&input.id)?)
    }
}
