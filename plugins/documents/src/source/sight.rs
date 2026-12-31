use std::collections::BTreeSet;

use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use super::gone::{is_gone, is_missing};
use super::reach::REACH;

const AT_ONCE: usize = 500;
const READERS: i64 = 20;

#[derive(Default)]
pub struct Sight {
    pub open: BTreeSet<String>,
    pub gone: BTreeSet<String>,
    pub closed: BTreeSet<String>,
}

pub fn still(person: Option<&str>, files: &[String]) -> Result<BTreeSet<String>> {
    let mut open = BTreeSet::new();
    for part in files.chunks(AT_ONCE) {
        open.extend(files::still(person, part)?);
    }
    Ok(open)
}

pub fn may_see(file: &str) -> Result<bool> {
    Ok(!files::still(None, &[file.to_owned()])?.is_empty())
}

pub fn sight(files: &[String]) -> Result<Sight> {
    let mut sight = Sight {
        open: still(None, files)?,
        ..Sight::default()
    };
    for file in files.iter().filter(|file| !sight.open.contains(*file)) {
        match files::get(file) {
            Ok(_) => {}
            Err(error) if is_gone(&error) => {
                sight.gone.insert(file.clone());
            }
            Err(error) if is_missing(&error) => {
                sight.closed.insert(file.clone());
            }
            Err(error) => return Err(error),
        }
    }
    Ok(sight)
}

pub struct Held {
    pub version: String,
    pub size: u64,
    pub blob: Blob,
}

pub fn opened(file: &str) -> Result<Held> {
    let missing = match files::get(file) {
        Ok(entry) => {
            return Ok(Held {
                blob: entry.open()?,
                version: entry.version,
                size: entry.size,
            });
        }
        Err(error) if is_missing(&error) => error,
        Err(error) => return Err(error),
    };
    let readers: Vec<(String, String)> = statement(
        r#"SELECT d."person", w."version" FROM "document" d
           JOIN "place" p ON p."id" IN (d."place", -d."place") JOIN "paper" w ON w."id" = d."paper"
           WHERE w."file" = $1 AND p."folder" = $2 ORDER BY d."id" LIMIT $3"#,
    )
    .bind(file.to_owned())
    .bind(REACH.to_owned())
    .bind(READERS)
    .rows()?;
    for (person, version) in readers {
        match files::open_for(&person, file) {
            Ok(blob) => {
                return Ok(Held {
                    size: blob.size,
                    version,
                    blob,
                });
            }
            Err(error) if is_missing(&error) => {}
            Err(error) => return Err(error),
        }
    }
    Err(missing)
}
