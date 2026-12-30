use acloud::prelude::*;

use super::access::{Access, MANAGES, changing};
use super::entries::in_turn;
use super::tables::{Folder, NewFolder, Said};
use super::types::Entry;
use crate::context::Caller;
use crate::linked;

const MOST_FOLDERS: i64 = 100;
const MOST_MOVED: usize = 100;
const MOST_SORTED: i64 = 1000;
const MOST_ASKED: usize = 200;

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
                JOIN "said" s ON s."event" = i."event" AND (s."blob" IS NOT NULL OR s."node" IS NOT NULL)
                WHERE i."folder" = f."id" AND s."position" >= m."since")
            FROM "folder" f JOIN "membership" m ON m."room" = f."room" AND m."person" = $1 AND m."state" = 'join'
            WHERE f."room" = $2 ORDER BY lower(f."name")"#,
    )
    .bind(caller.id.clone())
    .bind(room.to_owned())
    .rows()
}

macro_rules! filed {
    ($rest:literal) => {
        concat!(
            r#"FROM "said" s
            JOIN "membership" m ON m."room" = s."room" AND m."person" = $1 AND m."state" = 'join'
            LEFT JOIN "membership" o ON o."room" = s."room" AND o."person" = s."person"
            LEFT JOIN "filed" i ON i."event" = s."event"
            WHERE s."room" = $2 AND s."kind" = 'message' AND (s."blob" IS NOT NULL OR s."node" IS NOT NULL)
                AND s."position" >= m."since" AND i."folder" IS NOT DISTINCT FROM $3::bigint "#,
            $rest
        )
    };
}

const TURNED: &str = concat!(
    r#"SELECT s."event", count(*) OVER () "#,
    filed!(
        r#"ORDER BY CASE WHEN $4 AND NOT $5 THEN lower(o."name") END, CASE WHEN $4 AND $5 THEN lower(o."name") END DESC,
            CASE WHEN NOT $5 THEN s."position" END, s."position" DESC LIMIT $6 OFFSET $7"#
    )
);
const MEASURED: &str = concat!(
    r#"SELECT s."event", s."node", coalesce(s."file"->>'name', ''), coalesce((s."file"->>'size')::bigint, 0) "#,
    filed!(r#"ORDER BY s."position" DESC LIMIT $4"#)
);

type Measured = (String, Option<String>, String, i64);

#[derive(Default)]
pub struct Filed {
    pub entries: Vec<Entry>,
    pub total: i64,
    pub is_part: bool,
}

pub fn filed(
    caller: &Caller,
    room: &str,
    folder: Option<Id>,
    order: &Order<'_>,
    span: &Span,
) -> Result<Filed> {
    let mut is_part = false;
    let found: Vec<(String, i64)> = if matches!(order.by, "name" | "size") {
        let found;
        (found, is_part) = measured(caller, room, folder, order, span)?;
        found
    } else {
        acloud::db::statement(TURNED)
            .bind(caller.id.clone())
            .bind(room.to_owned())
            .bind(folder)
            .bind(order.by == "by")
            .bind(order.down)
            .bind(span.limit)
            .bind(span.skip)
            .rows()?
    };
    let total = found.first().map_or(0, |(_, total)| *total);
    let ids: Vec<String> = found.into_iter().map(|(event, _)| event).collect();
    Ok(Filed {
        entries: in_turn(caller, &ids)?,
        total,
        is_part,
    })
}

fn measured(
    caller: &Caller,
    room: &str,
    folder: Option<Id>,
    order: &Order<'_>,
    span: &Span,
) -> Result<(Vec<(String, i64)>, bool)> {
    let rows: Vec<Measured> = acloud::db::statement(MEASURED)
        .bind(caller.id.clone())
        .bind(room.to_owned())
        .bind(folder)
        .bind(MOST_SORTED)
        .rows()?;
    let total = i64::try_from(rows.len()).map_err(Error::internal)?;
    let nodes: Vec<&String> = rows.iter().filter_map(|row| row.1.as_ref()).collect();
    let is_part = total == MOST_SORTED || nodes.len() > MOST_ASKED;
    let known = linked::known(nodes.into_iter().take(MOST_ASKED))?;
    let (mut seen, hidden): (Vec<Measured>, Vec<Measured>) = rows
        .into_iter()
        .map(|row| known.measured(row))
        .partition(|(_, node, ..)| node.is_none());
    seen.sort_by_cached_key(|(_, _, name, size)| match order.by {
        "name" => (name.to_lowercase(), 0),
        _ => (String::new(), *size),
    });
    if order.down {
        seen.reverse();
    }
    let all = seen
        .into_iter()
        .chain(hidden)
        .map(|(event, ..)| (event, total));
    let skip = usize::try_from(span.skip).unwrap_or_default();
    let limit = usize::try_from(span.limit).unwrap_or_default();
    Ok((all.skip(skip).take(limit).collect(), is_part))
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
    let is_fine = known.iter().all(|said| {
        (said.blob.is_some() || said.node.is_some()) && said.position >= access.own.since
    });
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
