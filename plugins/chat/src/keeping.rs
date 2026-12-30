use acloud::ErrorKind;
use acloud::blobs::Blob;
use acloud::files::{self, Entry};
use acloud::prelude::*;

use crate::context::Caller;
use crate::linked;
use crate::messenger as chat;

const NAMES_TRIED: u32 = 20;

#[data]
pub struct KeptFile {
    pub id: String,
    pub name: String,
    pub folder: String,
    pub way: String,
}

fn numbered(name: &str, number: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, end)) if !stem.is_empty() => format!("{stem} ({number}).{end}"),
        _ => format!("{name} ({number})"),
    }
}

fn put(folder: &str, file: &Blob) -> Result<Entry> {
    let content = linked::copied(file)?;
    let mut free = file.name.clone();
    for number in 2..=NAMES_TRIED {
        match files::create(folder, &free, &content) {
            Err(error) if error.kind() == ErrorKind::Conflict => {
                free = numbered(&file.name, number);
            }
            made => return made,
        }
    }
    files::create(folder, &free, &content)
}

fn usable(folder: &str) -> Result<Entry> {
    match files::get(folder) {
        Ok(found) if found.is_folder() => Ok(found),
        Ok(_) => Err(Error::invalid("problem.folder")),
        Err(error) => Err(refused(error)),
    }
}

fn refused(error: Error) -> Error {
    match error.kind() {
        ErrorKind::NotFound | ErrorKind::Denied => Error::invalid("problem.folder"),
        _ => error,
    }
}

pub fn keep(caller: &Caller, event: &str, folder: &str) -> Result<KeptFile> {
    let found = chat::events(caller, &[event.to_owned()])?;
    let entry = found.into_iter().next().ok_or_else(Error::not_found)?;
    let file = entry.file.ok_or_else(Error::not_found)?;
    let into = usable(folder)?;
    let made = put(folder, &file).map_err(refused)?;
    Ok(KeptFile {
        way: linked::way(&acloud::cloud_address()?, &made),
        id: made.id,
        name: made.name,
        folder: into.name,
    })
}

#[acloud::pages(part)]
pub mod kept_files {
    use acloud::pages::{Answer, data};
    use acloud::prelude::*;

    use crate::context::caller;

    #[data]
    struct Wanted {
        event: String,
        folder: String,
    }

    #[post("/files/keep")]
    fn keep(wanted: Json<Wanted>) -> Result<Answer> {
        data(&super::keep(&caller()?, &wanted.event, &wanted.folder)?)
    }
}
