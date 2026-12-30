use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;
use acloud::sharing;

use crate::open;
use crate::rights::{self, Role};
use crate::seeking;
use crate::sources;
use crate::tables::Album;
use crate::timeline::Cell;
use crate::walking;

const MOST_PICTURES: i64 = 1_000;
const MOST_NAME: usize = 100;
const MOST_TOLD: usize = 500;

#[data]
#[derive(Clone)]
pub struct AlbumRow {
    pub id: i64,
    pub name: String,
    pub owner: String,
    pub mine: bool,
    pub editable: bool,
}

#[data]
pub struct Folder {
    pub id: String,
    pub name: String,
}

pub fn subject(album: i64) -> Subject {
    Subject::new("album", album)
}

pub fn all() -> Result<Vec<AlbumRow>> {
    let held = sharing::accessible(<Album as Table>::NAME, "view")?;
    let ids: Vec<i64> = held.iter().filter_map(|one| one.id.parse().ok()).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<(Id, String, String)> = statement(
        r#"SELECT "id", "name", "owner" FROM "album"
           WHERE "id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))
           ORDER BY lower("name"), "id""#,
    )
    .bind(Json(ids))
    .rows()?;
    let person = me()?.id;
    let owners: Vec<String> = rows.iter().map(|(_, _, owner)| owner.clone()).collect();
    let known = acloud::people(&owners)?;
    let is_editable = |id: Id| {
        let one = held.iter().find(|one| one.id == id.to_string());
        one.and_then(|one| Role::of(&one.actions)) == Some(Role::Edit)
    };
    Ok(rows
        .into_iter()
        .map(|(id, name, owner)| AlbumRow {
            id: id.get(),
            name,
            mine: owner == person,
            editable: is_editable(id),
            owner: known
                .iter()
                .find(|one| one.id == owner)
                .map(|one| one.name.clone())
                .unwrap_or_default(),
        })
        .collect())
}

fn named(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MOST_NAME {
        return Err(Error::invalid("a name has 1 to 100 characters"));
    }
    Ok(name.to_owned())
}

fn tell(people: &[String]) -> Result<()> {
    for person in people.iter().take(MOST_TOLD) {
        acloud::live::changed(sources::subject(person))?;
    }
    Ok(())
}

pub fn readers(album: i64) -> Result<Vec<String>> {
    Album::item(Id::from(album)).people("view")
}

pub fn told_after(album: i64, change: impl FnOnce() -> Result<()>) -> Result<()> {
    let mut people = readers(album).unwrap_or_default();
    change()?;
    people.extend(readers(album).unwrap_or_default());
    people.sort();
    people.dedup();
    tell(&people)?;
    acloud::live::changed(subject(album))
}

pub fn make(name: &str, ids: &[i64]) -> Result<i64> {
    let person = me()?.id;
    let name = named(name)?;
    let made: Option<(Id,)> =
        statement(r#"INSERT INTO "album" ("owner", "name") VALUES ($1, $2) RETURNING "id""#)
            .bind(person.clone())
            .bind(name.clone())
            .one()?;
    let (id,) = made.ok_or_else(Error::not_found)?;
    Album::item(id).register()?;
    seeking::put(id.get(), &name)?;
    put(id.get(), ids)?;
    tell(&[person])?;
    Ok(id.get())
}

pub fn rename(album: i64, name: &str) -> Result<()> {
    rights::require(album, "edit")?;
    let name = named(name)?;
    told_after(album, || {
        statement(r#"UPDATE "album" SET "name" = $2 WHERE "id" = $1"#)
            .bind(album)
            .bind(name.clone())
            .execute()?;
        seeking::put(album, &name)
    })
}

pub fn remove(album: i64) -> Result<()> {
    rights::require(album, "share")?;
    let people = readers(album)?;
    seeking::remove(album)?;
    Album::item(Id::from(album)).unregister()?;
    statement(r#"DELETE FROM "album" WHERE "id" = $1"#)
        .bind(album)
        .execute()?;
    tell(&people)?;
    acloud::live::changed(subject(album))
}

fn put(album: i64, ids: &[i64]) -> Result<()> {
    statement(
        r#"INSERT INTO "kept" ("album", "photo")
           SELECT $1, "id" FROM "photo" WHERE "person" = $2
           AND "id" IN (SELECT cast(jsonb_array_elements_text($3) AS bigint))
           ON CONFLICT ("album", "photo") DO NOTHING"#,
    )
    .bind(album)
    .bind(me()?.id)
    .bind(Json(ids.to_vec()))
    .execute()?;
    let count: Option<(i64,)> = statement(r#"SELECT count(*) FROM "kept" WHERE "album" = $1"#)
        .bind(album)
        .one()?;
    if count.unwrap_or_default().0 > MOST_PICTURES {
        return Err(Error::invalid("an album holds 1,000 pictures at most"));
    }
    Ok(())
}

pub fn add(album: i64, ids: &[i64]) -> Result<()> {
    rights::require(album, "edit")?;
    put(album, ids)?;
    acloud::live::changed(subject(album))
}

pub fn without(album: i64, ids: &[i64]) -> Result<()> {
    rights::require(album, "edit")?;
    statement(
        r#"DELETE FROM "kept" WHERE "album" = $1 AND "photo" IN (
               SELECT "id" FROM "photo" WHERE "file" IN (
                   SELECT "file" FROM "photo" WHERE "id" IN (
                       SELECT cast(jsonb_array_elements_text($2) AS bigint))))"#,
    )
    .bind(album)
    .bind(Json(ids.to_vec()))
    .execute()?;
    acloud::live::changed(subject(album))
}

type Row = (Id, String, String, String, String, i32, i64, bool, String);

pub struct Pictures {
    pub cells: Vec<Cell>,
    pub more: bool,
}

pub fn pictures(album: i64, most: i64) -> Result<Pictures> {
    rights::require(album, "view")?;
    let rows: Vec<Row> = statement(
        r#"SELECT * FROM (
               SELECT DISTINCT ON (p."file") p."id", p."file", p."version", p."name",
                      p."media_type", p."seconds", p."taken",
                      p."favourite" AND p."person" = $2 AS "favourite", p."glance"
               FROM "kept" k JOIN "photo" p ON p."id" = k."photo"
               WHERE k."album" = $1 AND p."gone" IS NULL ORDER BY p."file", p."person" <> $2, p."id") AS "all"
           ORDER BY "taken" DESC, "id" DESC"#,
    )
    .bind(album)
    .bind(me()?.id)
    .rows()?;
    let most = usize::try_from(most).unwrap_or_default();
    let shown = open::first(rows, |row| &row.1, most)?;
    Ok(Pictures {
        more: shown.len() >= most,
        cells: shown
            .into_iter()
            .map(
                |(id, file, version, name, media, seconds, taken, favourite, glance)| Cell {
                    id: id.get(),
                    file,
                    version,
                    name,
                    media,
                    seconds,
                    taken,
                    favourite,
                    glance,
                },
            )
            .collect(),
    })
}

pub fn reachable(ids: &[i64]) -> Result<Vec<(i64, String)>> {
    let held = sharing::accessible(<Album as Table>::NAME, "view")?;
    let albums: Vec<i64> = held.iter().filter_map(|one| one.id.parse().ok()).collect();
    if albums.is_empty() || ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<(Id, String)> = statement(
        r#"SELECT DISTINCT p."id", p."file" FROM "kept" k JOIN "photo" p ON p."id" = k."photo"
           WHERE p."gone" IS NULL AND k."album" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))
           AND p."id" IN (SELECT cast(jsonb_array_elements_text($2) AS bigint))"#,
    )
    .bind(Json(albums))
    .bind(Json(ids.to_vec()))
    .rows()?;
    let mut found: Vec<(i64, String)> = rows
        .into_iter()
        .map(|(id, file)| (id.get(), file))
        .collect();
    let open = open::of(&found)?;
    found.retain(|(id, _)| open.contains(id));
    Ok(found)
}

pub fn folders(album: i64) -> Result<Vec<Folder>> {
    rights::require(album, "share")?;
    let rows: Vec<(String,)> = statement(
        r#"SELECT DISTINCT s."folder" FROM "kept" k
           JOIN "within" w ON w."photo" = k."photo" JOIN "source" s ON s."id" = w."source"
           WHERE k."album" = $1 AND s."person" = $2"#,
    )
    .bind(album)
    .bind(me()?.id)
    .rows()?;
    let mut folders = Vec::new();
    for (id,) in rows {
        match files::get(&id) {
            Ok(folder) => folders.push(Folder {
                id,
                name: folder.name,
            }),
            Err(error) if walking::is_gone(&error) => {}
            Err(error) => return Err(error),
        }
    }
    folders.sort_by(|one, other| one.name.cmp(&other.name));
    Ok(folders)
}
