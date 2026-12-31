use acloud::ErrorKind;
use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::files::{self, Entry};
use acloud::pages;
use acloud::prelude::*;

use super::desk::open_desk;
use crate::format::{self, Format, parted};
use crate::source::{REACH, add, keep_all};

const HEAD: u32 = 1024;
const MOST_NAMES: usize = 50;

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Refusal {
    Kind,
    Failed,
}

#[data]
#[derive(Clone, Debug)]
pub struct Refused {
    pub name: String,
    pub why: Refusal,
}

#[data]
#[derive(Clone, Debug, Default)]
pub struct Brought {
    pub asks: bool,
    pub added: i64,
    pub refused: Vec<Refused>,
}

pub fn ending(name: &str, blob: &Blob) -> Result<Option<String>> {
    let head = blob.read(0, HEAD)?;
    let end = parted(name).1.to_lowercase();
    let told = format::of(name, "");
    Ok(format::of_content(&head).and_then(|found| match found {
        "office" => (told == Some(Format::Office)).then_some(end),
        _ if format::media(name) == format::media(&format!("x.{found}")) => {
            Some(if end.is_empty() {
                ".pdf".to_owned()
            } else {
                end
            })
        }
        _ => Some(format!(".{found}")),
    }))
}

fn named((name, end): (&str, &str), turn: usize) -> String {
    let stem = parted(name).0;
    match turn {
        0 => format!("{stem}{end}"),
        _ => format!("{stem} ({}){end}", turn + 1),
    }
}

pub fn put(folder: &str, name: (&str, &str), blob: &Blob) -> Result<Entry> {
    for turn in 0..MOST_NAMES {
        match files::create(folder, &named(name, turn), blob) {
            Err(error) if matches!(error.kind(), ErrorKind::Conflict) => {}
            made => return made,
        }
    }
    Err(Error::conflict("every such name is taken"))
}

pub fn bring() -> Result<Brought> {
    let person = me()?.id;
    let Some(folder) = open_desk(&person)? else {
        return Ok(Brought {
            asks: true,
            ..Brought::default()
        });
    };
    let mut brought = Brought::default();
    let mut added = Vec::new();
    for blob in pages::files() {
        let why = if let Some(end) = ending(&blob.name, &blob)? {
            match put(&folder.id, (&blob.name, &end), &blob) {
                Ok(entry) => {
                    added.push(entry);
                    continue;
                }
                Err(_) => Refusal::Failed,
            }
        } else {
            Refusal::Kind
        };
        brought.refused.push(Refused {
            name: blob.name.clone(),
            why,
        });
    }
    brought.added = i64::try_from(added.len()).unwrap_or(i64::MAX);
    take_in(&person, &folder.id, &added)?;
    Ok(brought)
}

pub fn bring_one(person: &str, name: (&str, &str), blob: &Blob) -> Result<Option<String>> {
    let Some(folder) = open_desk(person)? else {
        return Ok(None);
    };
    let entry = put(&folder.id, name, blob)?;
    let file = entry.id.clone();
    take_in(person, &folder.id, &[entry])?;
    Ok(Some(file))
}

pub fn take_in(person: &str, folder: &str, added: &[Entry]) -> Result<()> {
    let place = statement(
        r#"SELECT p."id", p."run" FROM "place" p JOIN "source" s ON s."id" = p."source"
           WHERE p."person" = $1 AND p."folder" IN ($2, $3) AND NOT s."is_out"
           ORDER BY p."folder" = $2 DESC LIMIT 1"#,
    )
    .bind(person.to_owned())
    .bind(folder.to_owned())
    .bind(REACH.to_owned())
    .one::<(i64, i64)>()?;
    match place {
        Some(place) => keep_all(added, person, place),
        None => add(folder).map(|_| ()),
    }
}

#[cfg(test)]
mod tests {
    use super::named;

    #[test]
    fn a_name_that_is_taken_gets_a_number_before_its_end() {
        assert_eq!(named(("Scan.PDF", ".pdf"), 0), "Scan.pdf");
        assert_eq!(named(("Scan.pdf", ".pdf"), 1), "Scan (2).pdf");
        assert_eq!(named(("ä", ".jpg"), 2), "ä (3).jpg");
    }
}
