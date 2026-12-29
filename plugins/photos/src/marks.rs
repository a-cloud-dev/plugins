use acloud::db::statement;
use acloud::files;
use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use crate::sources;
use crate::tables::Photo;

const MOST: usize = 5_000;

#[acloud::view]
pub struct Picture {
    pub id: i64,
    pub file: String,
    pub name: String,
    pub media: String,
    pub size: i64,
    pub taken: i64,
    pub width: i32,
    pub height: i32,
    pub seconds: i32,
    pub camera: String,
    pub lens: String,
    pub exposure: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub favourite: bool,
    pub archived: bool,
    pub readable: bool,
}

pub fn own(id: i64) -> Result<Photo> {
    let photo = Photo::query()
        .filter(Photo::ID.eq(id))
        .filter(Photo::PERSON.eq(me()?.id))
        .first()?
        .ok_or_else(Error::not_found)?;
    files::get(&photo.file)?;
    Ok(photo)
}

pub fn screen(id: i64) -> Result<Answer> {
    let photo = own(id)?;
    let answer = show(&Picture {
        id: photo.id.get(),
        file: photo.file.clone(),
        name: photo.name,
        media: photo.media_type,
        size: photo.size,
        taken: photo.taken,
        width: photo.width,
        height: photo.height,
        seconds: photo.seconds,
        camera: photo.camera,
        lens: photo.lens,
        exposure: photo.exposure,
        latitude: photo.latitude,
        longitude: photo.longitude,
        favourite: photo.favourite,
        archived: photo.archived,
        readable: photo.state != "odd",
    })?;
    Ok(answer
        .drive_file("small", &photo.file, Presentation::Thumbnail)
        .drive_file("whole", &photo.file, Presentation::Inline)
        .drive_file("original", &photo.file, Presentation::Download))
}

fn mark(sql: &'static str, ids: Vec<i64>, on: bool) -> Result<()> {
    if ids.len() > MOST {
        return Err(Error::invalid("choose 5,000 pictures at most"));
    }
    statement(sql)
        .bind(on)
        .bind(me()?.id)
        .bind(Json(ids))
        .execute()?;
    Ok(())
}

pub fn favourite(ids: Vec<i64>, on: bool) -> Result<()> {
    mark(
        r#"UPDATE "photo" SET "favourite" = $1 WHERE "person" = $2
           AND "id" IN (SELECT cast(jsonb_array_elements_text($3) AS bigint))"#,
        ids,
        on,
    )
}

pub fn archive(ids: Vec<i64>, on: bool) -> Result<()> {
    mark(
        r#"UPDATE "photo" SET "archived" = $1 WHERE "person" = $2
           AND "id" IN (SELECT cast(jsonb_array_elements_text($3) AS bigint))"#,
        ids,
        on,
    )
}

pub fn person_gone(person: &str) -> Result<()> {
    sources::person_gone(person)
}
