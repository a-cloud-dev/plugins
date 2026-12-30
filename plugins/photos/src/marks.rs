use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use crate::tables::Photo;
use crate::{albums, sources, walking};

const MOST: usize = 5_000;

#[data]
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
    pub place: String,
    pub place_de: String,
    pub favourite: bool,
    pub archived: bool,
    pub readable: bool,
    pub mapped: bool,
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

pub fn seen(id: i64) -> Result<Photo> {
    match own(id) {
        Err(error) if walking::is_gone(&error) => {}
        found => return found,
    }
    if albums::reachable(&[id])?.is_empty() {
        return Err(Error::not_found());
    }
    let mut photo = Photo::find(Id::from(id))?.ok_or_else(Error::not_found)?;
    photo.favourite = false;
    photo.archived = false;
    Ok(photo)
}

pub fn details(id: i64) -> Result<Picture> {
    let photo = seen(id)?;
    let is_own = photo.person == me()?.id && !photo.archived;
    Ok(Picture {
        mapped: is_own && photo.latitude.is_some() && photo.longitude.is_some(),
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
        place: photo.place,
        place_de: photo.place_de,
        favourite: photo.favourite,
        archived: photo.archived,
        readable: photo.state != "odd",
    })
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
    acloud::live::changed(sources::subject(&me()?.id))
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
