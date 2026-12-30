use acloud::db::statement;
use acloud::files::{self, Entry};
use acloud::prelude::*;

use crate::source::{add, fresh, is_missing};

fn noted(person: &str) -> Result<Option<(String, String)>> {
    statement(r#"SELECT "folder", "name" FROM "desk" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .one()
}

#[data]
#[derive(Clone, Debug)]
pub struct Inbox {
    pub name: String,
    pub place: Option<i64>,
    pub tags: bool,
    pub others: i64,
}

pub fn desk(person: &str) -> Result<Option<Inbox>> {
    let Some(entry) = open_desk(person)? else {
        return Ok(None);
    };
    let held = statement(
        r#"SELECT b."id", k."tags", coalesce((SELECT sum(p."others") FROM "place" p
               WHERE p."source" = b."source" AND p."person" = $1
                 AND (NOT p."mixed" OR p."checked" > $2)
                 AND (p."id" = b."id" OR starts_with(p."name", concat(b."name", ' / ')))), 0)::bigint
           FROM "desk" k LEFT JOIN "place" b ON b."person" = k."person" AND b."folder" = k."folder"
               AND NOT EXISTS (SELECT 1 FROM "source" s WHERE s."id" = b."source" AND s."is_out")
           WHERE k."person" = $1"#,
    )
    .bind(person.to_owned())
    .bind(fresh())
    .one::<(Option<i64>, bool, i64)>()?;
    let (place, tags, others) = held.unwrap_or_default();
    Ok(Some(Inbox {
        name: entry.name,
        place,
        tags,
        others,
    }))
}

pub fn change(tags: bool) -> Result<()> {
    statement(r#"UPDATE "desk" SET "tags" = $2 WHERE "person" = $1"#)
        .bind(me()?.id)
        .bind(tags)
        .execute()
        .map(|_| ())
}

pub fn open_desk(person: &str) -> Result<Option<Entry>> {
    let Some((folder, _)) = noted(person)? else {
        return Ok(None);
    };
    match files::get(&folder) {
        Ok(entry) if entry.is_folder() && entry.writable => Ok(Some(entry)),
        Ok(_) => Ok(None),
        Err(error) if is_missing(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

pub fn choose(folder: &str) -> Result<String> {
    let person = me()?.id;
    let entry = files::get(folder)?;
    if !entry.is_folder() || !entry.writable {
        return Err(Error::invalid("choose a folder that may be changed"));
    }
    add(&entry.id)?;
    statement(
        r#"INSERT INTO "desk" ("person", "folder", "name", "tags") VALUES ($1, $2, $3, false)
           ON CONFLICT ("person") DO UPDATE SET "folder" = excluded."folder",
               "name" = excluded."name""#,
    )
    .bind(person)
    .bind(entry.id)
    .bind(entry.name.clone())
    .execute()
    .map(|_| entry.name)
}
