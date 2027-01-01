use acloud::blobs;
use acloud::db::statement;
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;
use sha2::{Digest, Sha256};

use crate::jobs::work::RELEASE_PHOTOS;
use crate::tables::{NewPhoto, Photo};
use crate::text::id_list;
use crate::vcard::Picture;

pub const MOST_BYTES: usize = 600 * 1024;

fn hash(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn extension(media_type: &str) -> &str {
    media_type.rsplit('/').next().unwrap_or("jpeg")
}

pub fn keep(picture: &Picture) -> Result<Id> {
    let hash = hash(&picture.bytes);
    let known = Photo::query()
        .filter(Photo::HASH.eq(hash.clone()))
        .first()?;
    if let Some(known) = known {
        return Ok(known.id);
    }
    let name = format!("photo.{}", extension(picture.media_type));
    let blob = blobs::store(&name, picture.media_type, &picture.bytes)?;
    blob.keep()?;
    let made = Photo::insert(NewPhoto {
        hash,
        blob: blob.id,
        media_type: picture.media_type.to_owned(),
        made_at: Timestamp::now(),
    })?;
    Ok(made.id)
}

pub fn read(id: Id) -> Result<Option<Picture>> {
    let photo = Photo::get(id)?;
    Ok(Picture::new(blobs::get(&photo.blob)?.bytes()?))
}

pub fn size(id: Id) -> Result<usize> {
    Ok(usize::try_from(blob(id)?.size)?)
}

pub fn blob(id: Id) -> Result<blobs::Blob> {
    blobs::get(&Photo::get(id)?.blob)
}

pub fn faces(cards: &[Id]) -> Result<Vec<(Id, String)>> {
    if cards.is_empty() {
        return Ok(Vec::new());
    }
    statement(
        "SELECT c.id, p.blob FROM card c JOIN photo p ON p.id = c.photo
         WHERE c.id = ANY(cast(cast($1 AS text) AS bigint[]))",
    )
    .bind(id_list(cards))
    .rows()
}

pub fn with_faces(answer: Answer, faces: &[(Id, String)]) -> Answer {
    faces.iter().fold(answer, |answer, (card, blob)| {
        answer.kept_file(&format!("photo-{card}"), blob, Presentation::Inline)
    })
}

pub fn with_picked(answer: Answer, file: &str) -> Answer {
    if file.is_empty() {
        answer
    } else {
        answer.drive_file("picked", file, Presentation::Inline)
    }
}

const RELEASED_AT_ONCE: i64 = 200;

pub fn release_unused() -> Result<()> {
    let gone: Vec<(String,)> = statement(
        "DELETE FROM photo WHERE id IN (
           SELECT p.id FROM photo p WHERE p.made_at < now() - interval '1 day'
             AND NOT EXISTS (SELECT 1 FROM card c WHERE c.photo = p.id)
             AND NOT EXISTS (SELECT 1 FROM change h WHERE h.photo = p.id)
           ORDER BY p.id LIMIT $1)
         RETURNING blob",
    )
    .bind(RELEASED_AT_ONCE)
    .rows()?;
    gone.iter().try_for_each(|(blob,)| blobs::release(blob))?;
    match gone.is_empty() {
        true => Ok(()),
        false => RELEASE_PHOTOS.enqueue(&()),
    }
}
