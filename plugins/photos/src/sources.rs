use acloud::db::statement;
use acloud::farewell::Farewell;
use acloud::files;
use acloud::prelude::*;

use crate::seeking;
use crate::tables::Source;
use crate::{grouping, walking};

const MOST: usize = 50;

#[data]
#[derive(Clone)]
pub struct Place {
    pub id: i64,
    pub name: String,
    pub walked: bool,
    pub folder: String,
    pub writable: bool,
    pub recent: bool,
}

pub fn subject(person: &str) -> Subject {
    Subject::new("timeline", person)
}

pub struct Reach {
    pub open: Vec<Place>,
    pub lost: Vec<i64>,
}

fn of_person() -> Result<Vec<Source>> {
    Source::query()
        .filter(Source::PERSON.eq(me()?.id))
        .order_by("name")
        .all()
}

pub fn reach() -> Result<Reach> {
    let mut reach = Reach {
        open: Vec::new(),
        lost: Vec::new(),
    };
    let all = of_person()?;
    let recent = all.iter().filter_map(|source| source.used).max();
    for source in all {
        match files::get(&source.folder) {
            Ok(folder) => reach.open.push(Place {
                id: source.id.get(),
                name: folder.name,
                walked: source.walked,
                folder: folder.id,
                writable: folder.writable,
                recent: recent.is_some() && source.used == recent,
            }),
            Err(error) if walking::is_gone(&error) => reach.lost.push(source.id.get()),
            Err(error) => return Err(error),
        }
    }
    Ok(reach)
}

pub fn forget_lost() -> Result<()> {
    let lost = reach()?.lost;
    if lost.is_empty() {
        return Ok(());
    }
    statement(
        r#"DELETE FROM "source" WHERE "person" = $1
           AND "id" IN (SELECT cast(jsonb_array_elements_text($2) AS bigint))"#,
    )
    .bind(me()?.id)
    .bind(Json(lost))
    .execute()?;
    forget_strays(&me()?.id)
}

pub fn add(folder: &str) -> Result<i64> {
    let entry = files::get(folder)?;
    if !entry.is_folder() {
        return Err(Error::invalid("choose a folder"));
    }
    if of_person()?.len() >= MOST {
        return Err(Error::invalid("there are 50 folders at most"));
    }
    let made: Option<(Id,)> = statement(
        r#"INSERT INTO "source" ("person", "folder", "name", "round", "again", "walked")
           VALUES ($1, $2, $3, 0, $4, false)
           ON CONFLICT ("person", "folder")
           DO UPDATE SET "name" = excluded."name", "again" = excluded."again"
           RETURNING "id""#,
    )
    .bind(me()?.id)
    .bind(entry.id)
    .bind(entry.name)
    .bind(Timestamp::now())
    .one()?;
    made.map(|(id,)| id.get()).ok_or_else(Error::not_found)
}

pub fn used(id: i64) -> Result<()> {
    statement(r#"UPDATE "source" SET "used" = $1 WHERE "id" = $2"#)
        .bind(Timestamp::now())
        .bind(id)
        .execute()?;
    Ok(())
}

pub fn remove(id: i64) -> Result<()> {
    let person = me()?.id;
    let gone = statement(r#"DELETE FROM "source" WHERE "id" = $1 AND "person" = $2"#)
        .bind(id)
        .bind(person.clone())
        .execute()?;
    if gone == 0 {
        return Err(Error::not_found());
    }
    forget_strays(&person)
}

pub fn forget_strays(person: &str) -> Result<()> {
    statement(
        r#"DELETE FROM "photo" WHERE "person" = $1
           AND NOT EXISTS (SELECT 1 FROM "within" WHERE "within"."photo" = "photo"."id")"#,
    )
    .bind(person.to_owned())
    .execute()?;
    grouping::forget_empty()
}

pub fn withdrawn(folder: &str) -> Result<()> {
    let holding = Source::query()
        .filter(Source::FOLDER.eq(folder.to_owned()))
        .all()?;
    let granted = files::granted()?;
    for source in holding {
        let is_given = granted.iter().any(|grant| grant.folder.id == source.folder);
        if !is_given {
            drop_source(&source)?;
        }
    }
    walk_all_again()
}

pub fn drop_source(source: &Source) -> Result<()> {
    statement(r#"DELETE FROM "source" WHERE "id" = $1"#)
        .bind(source.id)
        .execute()?;
    forget_strays(&source.person)
}

pub fn walk_all_again() -> Result<()> {
    statement(r#"UPDATE "source" SET "again" = $1 WHERE "again" IS NULL"#)
        .bind(Timestamp::now())
        .execute()?;
    Ok(())
}

pub fn person_gone(gone: &Farewell) -> Result<()> {
    for album in gone.things()? {
        if album.shares.is_empty() {
            let id = album.id.parse::<Id>()?;
            seeking::remove(id.get())?;
            gone.unregister(&album)?;
            statement(r#"DELETE FROM "album" WHERE "id" = $1"#)
                .bind(id)
                .execute()?;
        }
    }
    for table in [
        r#"DELETE FROM "consent" WHERE "person" = $1"#,
        r#"DELETE FROM "someone" WHERE "owner" = $1"#,
        r#"DELETE FROM "photo" WHERE "person" = $1"#,
        r#"DELETE FROM "source" WHERE "person" = $1"#,
        r#"DELETE FROM "sight" WHERE "person" = $1"#,
    ] {
        statement(table).bind(gone.person().to_owned()).execute()?;
    }
    Ok(())
}
