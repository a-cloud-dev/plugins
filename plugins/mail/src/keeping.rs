use acloud::ErrorKind;
use acloud::blobs::Blob;
use acloud::files::{self, Entry};
use acloud::prelude::*;

use crate::compose::MOST_PEOPLE;
use crate::language::refuse;
use crate::mailbox;
use crate::mime;
use crate::office;

const AT_ONCE: usize = 20;
const NAMES_TRIED: u32 = 20;
const LONGEST_NAME: usize = 120;
const MOST_BYTES: usize = 250;
const ROOM_FOR_A_NUMBER: usize = 12;
const REFUSED: [&str; 2] = [".part", ".filepart"];

#[data]
pub struct KeptFiles {
    pub count: usize,
    pub failed: Vec<String>,
    pub name: String,
    pub folder: String,
    pub way: String,
}

#[data]
pub struct ChosenFile {
    pub outside: bool,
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

pub fn choose(id: &str, people: &[String]) -> Result<ChosenFile> {
    let entry = files::get(id)?;
    if entry.is_folder() {
        return Err(Error::not_found());
    }
    Ok(ChosenFile {
        outside: (1..=MOST_PEOPLE).contains(&people.len()) && mailbox::are_strangers(people)?,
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

fn whole(message: &str) -> Result<(String, Blob)> {
    let subject = mailbox::letter(message)?.head.subject;
    let open = match office::shared(mailbox::source(message)?) {
        Err(error) if error.kind() == ErrorKind::Invalid => mailbox::source(message)?,
        open => open?,
    };
    Ok((title(&subject), open))
}

fn parts(name: &str) -> (String, String) {
    let lower = name.to_lowercase();
    let name = match REFUSED.iter().any(|end| lower.ends_with(end)) {
        true => format!("{name}_"),
        false => name.to_owned(),
    };
    let (stem, end) = mime::fitting(&name, MOST_BYTES - ROOM_FOR_A_NUMBER);
    (stem.to_owned(), end.to_owned())
}

fn put(folder: &Entry, name: &str, file: &Blob) -> Result<Entry> {
    let (stem, end) = parts(name);
    let mut free = format!("{stem}{end}");
    for number in 2..=NAMES_TRIED {
        match files::create(&folder.id, &free, file) {
            Err(error) if error.kind() == ErrorKind::Conflict => {
                free = format!("{stem} ({number}){end}");
            }
            made => return made,
        }
    }
    let chance = Uuid::random().to_string();
    files::create(
        &folder.id,
        &format!("{stem} ({}){end}", mime::cut(&chance, 8)),
        file,
    )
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

fn each(message: &str, wanted: &[u32], into: &Entry) -> Result<(Vec<Entry>, Vec<String>)> {
    let known = mailbox::letter(message)?.parts;
    let (mut made, mut failed, mut first) = (Vec::new(), Vec::new(), None);
    for index in wanted {
        let file = mailbox::part(message, *index);
        match file.and_then(|file| put(into, &file.name, &file)) {
            Ok(entry) => made.push(entry),
            Err(error) => {
                acloud::log::warn!("a file of a mail was not saved: {error}");
                let name = known.iter().find(|part| part.index == *index);
                let name = name.map(|part| part.name.clone());
                failed.push(name.unwrap_or_else(|| (index + 1).to_string()));
                first.get_or_insert(error);
            }
        }
    }
    match first {
        Some(error) if made.is_empty() => Err(error),
        _ => Ok((made, failed)),
    }
}

pub fn keep(message: &str, wanted: &[u32], folder: &str) -> Result<KeptFiles> {
    if wanted.len() > AT_ONCE {
        return Err(Error::invalid("too many files at once"));
    }
    let into = usable(folder)?;
    let (made, failed) = match wanted {
        [] => {
            let (name, mail) = whole(message)?;
            (vec![put(&into, &name, &mail)?], Vec::new())
        }
        _ => each(message, wanted, &into)?,
    };
    let first = made.first().ok_or_else(Error::not_found)?;
    Ok(KeptFiles {
        count: made.len(),
        failed,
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
        data(&super::choose(&input.id, &input.people)?)
    }
}
