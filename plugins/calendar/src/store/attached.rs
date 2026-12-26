use acloud::blobs::{self, Blob};
use acloud::db;
use acloud::prelude::*;

use super::now;
use super::tables::{Attached, NewAttached};

const KEPT_SECONDS: i64 = 40 * 86_400;
const FOLD: &str = "\r\n ";
const LOOKED_AT_ONCE: i64 = 20;

pub fn attach(file: &Blob) -> Result<String> {
    file.keep()?;
    let key = Uuid::random().to_string();
    Attached::insert(NewAttached {
        key: key.clone(),
        person: me()?.id,
        blob: file.id.clone(),
        name: file.name.clone(),
        looked: now(),
    })?;
    Ok(key)
}

pub struct Held {
    pub person: String,
    blob: String,
}

impl Held {
    pub fn file(&self) -> Result<Blob> {
        blobs::get(&self.blob)
    }
}

pub fn attached(key: &str) -> Result<Held> {
    let found = Attached::query()
        .filter(Attached::KEY.eq(key.to_owned()))
        .first()?;
    let found = found.ok_or_else(Error::not_found)?;
    Ok(Held {
        person: found.person,
        blob: found.blob,
    })
}

fn is_used(key: &str) -> Result<bool> {
    let found = db::statement(
        r#"SELECT EXISTS (SELECT 1 FROM "event" WHERE strpos(replace("data", $2, ''), $1) > 0)
             OR EXISTS (SELECT 1 FROM "trash" WHERE strpos(replace("data", $2, ''), $1) > 0)
             OR EXISTS (SELECT 1 FROM "undo" WHERE strpos("steps"::text, $1) > 0)"#,
    );
    let found = found
        .bind(key.to_owned())
        .bind(FOLD.to_owned())
        .one::<(bool,)>()?;
    Ok(found.is_none_or(|(is_used,)| is_used))
}

pub fn drop_unused_files() -> Result<()> {
    let old = db::statement(
        r#"SELECT "id", "key", "blob" FROM "attached" WHERE "looked" < $1
           ORDER BY "looked" LIMIT $2"#,
    )
    .bind(now() - KEPT_SECONDS)
    .bind(LOOKED_AT_ONCE)
    .rows::<(Id, String, String)>()?;
    for (id, key, blob) in old {
        if is_used(&key)? {
            db::statement(r#"UPDATE "attached" SET "looked" = $2 WHERE "id" = $1"#)
                .bind(id)
                .bind(now())
                .execute()?;
        } else {
            blobs::release(&blob)?;
            Attached::delete(id)?;
        }
    }
    Ok(())
}
