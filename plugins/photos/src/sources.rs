use std::time::Duration;

use acloud::db::statement;
use acloud::farewell::Farewell;
use acloud::files;
use acloud::prelude::*;

use crate::tables::Source;
use crate::{grouping, walking};
use crate::{open, seeking};

const MOST: usize = 50;
const KEPT: Duration = Duration::from_secs(30 * 24 * 60 * 60);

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

#[data]
#[derive(Clone, Default)]
pub struct Lost {
    pub sources: Vec<i64>,
    pub photos: Vec<i64>,
}

pub struct Reach {
    pub open: Vec<Place>,
    pub lost: Lost,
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
        lost: Lost::default(),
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
            Err(error) if walking::is_gone(&error) => reach.lost.sources.push(source.id.get()),
            Err(error) => return Err(error),
        }
    }
    Ok(reach)
}

pub fn checked<T>(make: impl Fn(&Reach) -> Result<(T, Vec<String>)>) -> Result<(T, Reach)> {
    let mut reach = reach()?;
    let (made, files) = make(&reach)?;
    if open::are_all(&files)? {
        return Ok((made, reach));
    }
    reach.lost.photos = open::shut(&me()?.id)?;
    let (made, _) = make(&reach)?;
    Ok((made, reach))
}

pub fn add(folder: &str) -> Result<i64> {
    let entry = files::get(folder)?;
    if !entry.is_folder() {
        return Err(Error::invalid("choose a folder"));
    }
    if reach()?.open.len() >= MOST {
        return Err(Error::invalid("there are 50 folders at most"));
    }
    let made: Option<(Id,)> = statement(
        r#"INSERT INTO "source" ("person", "folder", "name", "round", "again", "walked")
           VALUES ($1, $2, $3, 0, $4, false)
           ON CONFLICT ("person", "folder")
           DO UPDATE SET "name" = excluded."name", "again" = excluded."again", "gone" = NULL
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
            is_missing(source.id)?;
            acloud::live::changed(subject(&source.person))?;
        }
    }
    walk_all_again()
}

pub fn is_missing(id: Id) -> Result<()> {
    for hide in [
        r#"UPDATE "source" SET "gone" = now() WHERE "gone" IS NULL AND "id" = $1"#,
        r#"UPDATE "photo" SET "gone" = now() WHERE "gone" IS NULL
           AND "id" IN (SELECT "photo" FROM "within" WHERE "source" = $1)
           AND NOT EXISTS (
               SELECT 1 FROM "within" JOIN "source" ON "source"."id" = "within"."source"
               WHERE "within"."photo" = "photo"."id" AND "source"."gone" IS NULL)"#,
    ] {
        statement(hide).bind(id).execute()?;
    }
    Ok(())
}

pub fn look_again_for_missing() -> Result<()> {
    statement(r#"UPDATE "source" SET "again" = $1 WHERE "again" IS NULL AND "gone" IS NOT NULL"#)
        .bind(Timestamp::now())
        .execute()?;
    Ok(())
}

pub fn forget_long_gone() -> Result<()> {
    let before = Timestamp::now().minus(KEPT);
    for forget in [
        r#"DELETE FROM "photo" WHERE "gone" < $1"#,
        r#"DELETE FROM "source" WHERE "gone" < $1"#,
    ] {
        statement(forget).bind(before).execute()?;
    }
    grouping::forget_empty()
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
