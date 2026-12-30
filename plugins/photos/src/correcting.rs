use acloud::ErrorKind;
use acloud::blobs::Blob;
use acloud::files::{self, Node};
use acloud::prelude::*;

use crate::content::Content;
use crate::tables::Photo;
use crate::{following, marks, reading, sources};

const LOOKED_AT: usize = 3;
const SIGNS: usize = 12;

#[data]
pub struct Corrected {
    pub version: String,
}

fn is_kind(media_type: &str, head: &[u8]) -> bool {
    match media_type {
        "image/jpeg" => head.starts_with(b"\xff\xd8\xff"),
        "image/png" => head.starts_with(b"\x89PNG\r\n\x1a\n"),
        "image/webp" => head.starts_with(b"RIFF") && head.get(8..12) == Some(b"WEBP"),
        _ => false,
    }
}

fn can_be(media_type: &str) -> bool {
    matches!(media_type, "image/jpeg" | "image/png" | "image/webp")
}

pub fn possible(seen: &[(i64, String)], wanted: &[i64]) -> Result<Vec<i64>> {
    let near: Vec<i64> = wanted.iter().copied().take(LOOKED_AT).collect();
    let own = Photo::query()
        .filter(Photo::ID.is_in(near))
        .filter(Photo::PERSON.eq(me()?.id))
        .all()?;
    let mut found = Vec::new();
    for photo in own {
        let id = photo.id.get();
        if can_be(&photo.media_type)
            && seen.iter().any(|(known, _)| *known == id)
            && files::get(&photo.file).is_ok_and(|entry| entry.writable)
        {
            found.push(id);
        }
    }
    Ok(found)
}

fn check(photo: &Photo, picture: &Blob) -> Result<()> {
    let head = picture.read(0, u32::try_from(SIGNS).unwrap_or(u32::MAX))?;
    if !can_be(&photo.media_type) || !is_kind(&photo.media_type, &head) {
        return Err(Error::invalid("problem.kind"));
    }
    reading::facts(&photo.media_type, &mut Content::of(picture))
        .map(|_| ())
        .map_err(|_| Error::invalid("problem.kind"))
}

fn save(id: i64, version: &str, picture: &Blob) -> Result<Corrected> {
    let photo = marks::own(id)?;
    let entry = files::get(&photo.file)?;
    if !entry.writable {
        return Err(Error::invalid("problem.readOnly"));
    }
    check(&photo, picture)?;
    let kept = match files::replace(&photo.file, picture, version) {
        Err(error) if error.kind() == ErrorKind::Conflict => {
            return Err(Error::invalid("problem.changed"));
        }
        kept => kept?,
    };
    following::changed(&Node::File(photo.file))?;
    acloud::live::changed(sources::subject(&me()?.id))?;
    Ok(Corrected {
        version: kept.version,
    })
}

#[acloud::pages(part)]
pub mod handlers {
    use acloud::pages::{Answer, data, files};
    use acloud::prelude::*;

    #[data]
    struct Read {
        version: String,
    }

    #[post("/photos/{id}/correct")]
    fn correct(id: i64, read: Json<Read>) -> Result<Answer> {
        match files().first() {
            Some(picture) => data(&super::save(id, &read.version, picture)?),
            None => Err(Error::invalid("problem.kind")),
        }
    }
}
