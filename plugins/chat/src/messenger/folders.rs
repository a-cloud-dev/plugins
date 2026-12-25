use acloud::prelude::*;

use super::access::{Access, MANAGES, changing};
use super::entries::events;
use super::tables::{Folder, NewFolder, Said};
use super::types::Entry;
use crate::context::Caller;

const MOST_FOLDERS: i64 = 100;
const MOST_MOVED: usize = 100;

pub struct Order<'a> {
    pub by: &'a str,
    pub down: bool,
}

pub struct Span {
    pub skip: i64,
    pub limit: i64,
}

pub fn folders(caller: &Caller, room: &str) -> Result<Vec<(Id, String, i64)>> {
    acloud::db::statement(
        r#"SELECT f."id", f."name", (SELECT count(*) FROM "filed" i
                JOIN "said" s ON s."event" = i."event" AND s."blob" IS NOT NULL
                WHERE i."folder" = f."id" AND s."position" >= m."since")
            FROM "folder" f JOIN "membership" m ON m."room" = f."room" AND m."person" = $1 AND m."state" = 'join'
            WHERE f."room" = $2 ORDER BY lower(f."name")"#,
    )
    .bind(caller.id.clone())
    .bind(room.to_owned())
    .rows()
}

pub fn filed(
    caller: &Caller,
    room: &str,
    folder: Option<Id>,
    order: &Order<'_>,
    span: &Span,
) -> Result<Vec<Entry>> {
    let found: Vec<(String,)> = acloud::db::statement(
        r#"SELECT w."event" FROM (SELECT s."event",
                CASE $4 WHEN 'name' THEN lower(s."file"->>'name') WHEN 'by' THEN lower(o."name") END AS "word",
                CASE $4 WHEN 'size' THEN (s."file"->>'size')::bigint ELSE s."position" END AS "number"
            FROM "said" s
            JOIN "membership" m ON m."room" = s."room" AND m."person" = $1 AND m."state" = 'join'
            LEFT JOIN "membership" o ON o."room" = s."room" AND o."person" = s."person"
            LEFT JOIN "filed" i ON i."event" = s."event"
            WHERE s."room" = $2 AND s."kind" = 'message' AND s."blob" IS NOT NULL
                AND s."position" >= m."since" AND i."folder" IS NOT DISTINCT FROM $3::bigint) w
            ORDER BY CASE WHEN NOT $5 THEN w."word" END, CASE WHEN $5 THEN w."word" END DESC,
                CASE WHEN NOT $5 THEN w."number" END, CASE WHEN $5 THEN w."number" END DESC
            LIMIT $6 OFFSET $7"#,
    )
    .bind(caller.id.clone())
    .bind(room.to_owned())
    .bind(folder)
    .bind(order.by.to_owned())
    .bind(order.down)
    .bind(span.limit)
    .bind(span.skip)
    .rows()?;
    let ids: Vec<String> = found.into_iter().map(|(event,)| event).collect();
    let mut entries = events(caller, &ids)?;
    entries.sort_by_key(|entry| ids.iter().position(|id| *id == entry.id));
    Ok(entries)
}

fn sorting(caller: &Caller, room: &str) -> Result<Access> {
    let access = changing(caller, room)?;
    if access.talk.led && access.own.power < MANAGES {
        return Err(Error::denied());
    }
    Ok(access)
}

fn folder_in(room: &str, id: Id) -> Result<Folder> {
    Folder::query()
        .filter(Folder::ID.eq(id))
        .filter(Folder::ROOM.eq(room))
        .first()?
        .ok_or_else(Error::not_found)
}

fn free_name(room: &str, name: &str, own: Option<Id>) -> Result<()> {
    let wanted = name.to_lowercase();
    let known = Folder::query().filter(Folder::ROOM.eq(room)).all()?;
    let is_taken = known
        .iter()
        .any(|folder| Some(folder.id) != own && folder.name.to_lowercase() == wanted);
    if is_taken {
        return Err(Error::invalid("problem.folderTaken"));
    }
    Ok(())
}

pub fn add_folder(caller: &Caller, room: &str, name: &str) -> Result<Id> {
    sorting(caller, room)?;
    free_name(room, name, None)?;
    if Folder::query().filter(Folder::ROOM.eq(room)).count()? >= MOST_FOLDERS {
        return Err(Error::conflict("problem.tooMany"));
    }
    Folder::insert(NewFolder {
        room: room.to_owned(),
        name: name.to_owned(),
    })
    .map(|folder| folder.id)
}

pub fn rename_folder(caller: &Caller, room: &str, id: Id, name: &str) -> Result<()> {
    sorting(caller, room)?;
    let folder = folder_in(room, id)?;
    free_name(room, name, Some(id))?;
    Folder {
        name: name.to_owned(),
        ..folder
    }
    .update()
    .map(drop)
}

pub fn remove_folder(caller: &Caller, room: &str, id: Id) -> Result<()> {
    sorting(caller, room)?;
    folder_in(room, id)?;
    Folder::delete(id)
}

pub fn put_away(caller: &Caller, room: &str, ids: &[String], folder: Option<Id>) -> Result<()> {
    let access = sorting(caller, room)?;
    if ids.is_empty() || ids.len() > MOST_MOVED {
        return Err(Error::invalid("problem.tooMany"));
    }
    if let Some(folder) = folder {
        folder_in(room, folder)?;
    }
    let mut wanted = ids.to_vec();
    wanted.sort();
    wanted.dedup();
    let known = Said::query()
        .filter(Said::ROOM.eq(room))
        .filter(Said::EVENT.is_in(wanted.iter().cloned()))
        .all()?;
    let is_fine = known
        .iter()
        .all(|said| said.blob.is_some() && said.position >= access.own.since);
    if known.len() != wanted.len() || !is_fine {
        return Err(Error::not_found());
    }
    acloud::db::statement(
        r#"DELETE FROM "filed" WHERE "event" = ANY(ARRAY(SELECT jsonb_array_elements_text($1::jsonb)))"#,
    )
    .bind(Json(wanted.clone()))
    .execute()?;
    let Some(folder) = folder else {
        return Ok(());
    };
    acloud::db::statement(
        r#"INSERT INTO "filed" ("event", "folder") SELECT value, $2 FROM jsonb_array_elements_text($1::jsonb)"#,
    )
    .bind(Json(wanted))
    .bind(folder)
    .execute()
    .map(drop)
}

pub fn unfile(event: &str) -> Result<()> {
    acloud::db::statement(r#"DELETE FROM "filed" WHERE "event" = $1"#)
        .bind(event.to_owned())
        .execute()
        .map(drop)
}
