use std::io::BufRead;

use acloud::blobs::{self, Blob};
use acloud::files::{self, Entry};
use acloud::prelude::*;
use acloud::{ErrorKind, pages};

use crate::{WORK, kinds, marks, parts, sources, walking};

const NAMES_TRIED: u32 = 20;

#[data]
pub struct Stored {
    pub is_new: bool,
}

fn numbered(name: &str, number: u32) -> String {
    match name.rsplit_once('.') {
        Some((stem, end)) if !stem.is_empty() => format!("{stem} ({number}).{end}"),
        _ => format!("{name} ({number})"),
    }
}

fn usable(folder: &str) -> Result<Entry> {
    match files::get(folder) {
        Ok(found) if found.is_folder() && found.writable => Ok(found),
        Ok(_) => Err(Error::invalid("problem.readOnly")),
        Err(error) if walking::is_gone(&error) => Err(Error::invalid("problem.readOnly")),
        Err(error) => Err(error),
    }
}

fn put(folder: &str, name: &str, content: &Blob) -> Result<Entry> {
    let mut free = name.to_owned();
    for number in 2..=NAMES_TRIED {
        match files::create(folder, &free, content) {
            Err(error) if error.kind() == ErrorKind::Conflict => free = numbered(name, number),
            made => return made,
        }
    }
    files::create(folder, &free, content)
}

fn copied(file: &Entry) -> Result<Blob> {
    let source = file.open()?;
    let mut source = source.reader();
    let mut copy = blobs::create(&file.name, &file.media_type)?;
    loop {
        let part = source.fill_buf()?;
        let length = part.len();
        if length == 0 {
            return copy.finish();
        }
        copy.write(part)?;
        source.consume(length);
    }
}

fn is_same(one: &Entry, other: &Entry) -> Result<bool> {
    if one.size != other.size {
        return Ok(false);
    }
    let (one, other) = (one.open()?, other.open()?);
    let (mut one, mut other) = (one.reader(), other.reader());
    loop {
        let (left, right) = (one.fill_buf()?, other.fill_buf()?);
        let length = left.len().min(right.len());
        if length == 0 {
            return Ok(left.len() == right.len());
        }
        if left[..length] != right[..length] {
            return Ok(false);
        }
        one.consume(length);
        other.consume(length);
    }
}

fn is_there(folder: &str, file: &Entry) -> Result<bool> {
    let numbers = (2..=NAMES_TRIED).map(|number| numbered(&file.name, number));
    let names: Vec<String> = numbers.chain([file.name.clone()]).collect();
    for entry in files::all(Some(folder))? {
        if names.contains(&entry.name) && is_same(&entry, file)? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn store(photo: i64, folder: &str) -> Result<Stored> {
    let file = files::get(&marks::seen(photo)?.file)?;
    let into = usable(folder)?;
    let is_new = !is_there(&into.id, &file)?;
    if is_new {
        put(&into.id, &file.name, &copied(&file)?)?;
    }
    Ok(Stored { is_new })
}

pub fn bring(folder: &str) -> Result<i64> {
    let sent = pages::files();
    take(folder, &sent)
}

fn take(folder: &str, sent: &[Blob]) -> Result<i64> {
    let into = usable(folder)?;
    if sent.iter().any(|file| kinds::of_name(&file.name).is_none()) {
        return Err(Error::invalid("problem.kind"));
    }
    for file in sent {
        put(&into.id, &file.name, file)?;
    }
    let source = sources::add(&into.id)?;
    sources::used(source)?;
    parts::tell(WORK, "")?;
    Ok(source)
}

#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, redirect};
    use acloud::prelude::*;

    use crate::sight::Seen;

    use crate::timeline;

    #[data]
    struct Into {
        folder: String,
    }

    #[get("/folders/{id}", read_only)]
    fn folder(id: i64, seen: Query<Seen>) -> Result<Answer> {
        seen.on(format!("/folders/{id}"), |view| timeline::folder(id, view))
    }

    #[post("/pictures")]
    fn bring(into: Json<Into>) -> Result<Answer> {
        Ok(redirect(format!(
            "/folders/{}",
            super::bring(&into.folder)?
        )))
    }

    #[post("/photos/{id}/store")]
    fn store(id: i64, into: Json<Into>) -> Result<Answer> {
        data(&super::store(id, &into.folder)?)
    }
}

#[cfg(test)]
mod tests {
    use acloud::blobs;
    use acloud::testing::TestApp;

    use super::take;

    fn sent(name: &str) -> acloud::Result<Vec<blobs::Blob>> {
        let mut upload = blobs::create(name, "image/jpeg")?;
        upload.write(b"picture")?;
        Ok(vec![upload.finish()?])
    }

    fn inside(app: &mut TestApp, folder: &str) -> acloud::Result<Vec<String>> {
        app.run(|| {
            let all = acloud::files::all(Some(folder))?;
            Ok(all.into_iter().map(|entry| entry.name).collect())
        })
    }

    fn started(writable: bool) -> acloud::Result<(TestApp, String)> {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR"))?;
        app.sign_in("1", "Ada");
        let folder = app.stand_ins().add_folder(None, "Phone");
        app.stand_ins().give_file("1", &folder, writable);
        Ok((app, folder))
    }

    #[test]
    fn what_is_brought_lies_in_the_chosen_folder_and_overwrites_nothing() -> acloud::Result<()> {
        let (mut app, folder) = started(true)?;

        app.run(|| take(&folder, &sent("a.jpg")?))?;
        app.run(|| take(&folder, &sent("a.jpg")?))?;

        assert_eq!(inside(&mut app, &folder)?, ["a (2).jpg", "a.jpg"]);
        Ok(())
    }

    #[test]
    fn a_folder_that_may_only_be_read_and_other_kinds_take_nothing() -> acloud::Result<()> {
        let (mut app, folder) = started(false)?;
        assert!(app.run(|| take(&folder, &sent("a.jpg")?)).is_err());

        let (mut app, folder) = started(true)?;
        assert!(app.run(|| take(&folder, &sent("a.exe")?)).is_err());
        assert!(inside(&mut app, &folder)?.is_empty());
        Ok(())
    }
}
