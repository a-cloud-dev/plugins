use std::time::Duration;

use acloud::db::{save, statement};
use acloud::farewell::Farewell;
use acloud::files;
use acloud::prelude::*;
use acloud::{Standing, standing_of};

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
    for source in holding {
        if !open::is_for(&source.person, &source.folder)? {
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

fn has_anything_open(person: &str) -> Result<bool> {
    let rows: Vec<(String,)> =
        statement(r#"SELECT "folder" FROM "source" WHERE "person" = $1 LIMIT 500"#)
            .bind(person.to_owned())
            .rows()?;
    let folders: Vec<String> = rows.into_iter().map(|(folder,)| folder).collect();
    Ok(!open::for_person(person, &folders)?.is_empty())
}

fn stop_the_days_of_the_absent() -> Result<()> {
    let mut last = String::new();
    loop {
        let people: Vec<(String,)> = statement(
            r#"SELECT DISTINCT "person" FROM "source"
               WHERE "gone" IS NOT NULL AND "person" > $1 ORDER BY "person" LIMIT 500"#,
        )
        .bind(last.clone())
        .rows()?;
        let Some((newest,)) = people.last() else {
            return Ok(());
        };
        last.clone_from(newest);
        let ids: Vec<&str> = people.iter().map(|(person,)| person.as_str()).collect();
        let standings = standing_of(&ids)?;
        for ((person,), standing) in people.into_iter().zip(standings) {
            if standing == Standing::Active || has_anything_open(&person)? {
                continue;
            }
            for begin_again in [
                r#"UPDATE "photo" SET "gone" = $1 WHERE "gone" IS NOT NULL AND "person" = $2"#,
                r#"UPDATE "source" SET "gone" = $1 WHERE "gone" IS NOT NULL AND "person" = $2"#,
            ] {
                let now = Timestamp::now();
                statement(begin_again)
                    .bind(now)
                    .bind(person.clone())
                    .execute()?;
            }
        }
    }
}

pub fn forget_long_gone() -> Result<()> {
    stop_the_days_of_the_absent()?;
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
    statement(
        r#"UPDATE "source" SET "again" = greatest($1, "begun" + interval '1 minute')
           WHERE "again" IS NULL"#,
    )
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

pub fn person_gone(gone: &Farewell) -> Result<()> {
    for album in gone.things()? {
        if album.shares.is_empty() {
            let id = album.id.parse::<Id>()?;
            seeking::remove(id.get())?;
            statement(r#"DELETE FROM "album" WHERE "id" = $1"#)
                .bind(id)
                .execute()?;
            save()?;
            gone.unregister(&album)?;
        }
    }
    for table in [
        r#"DELETE FROM "consent" WHERE "person" = $1"#,
        r#"DELETE FROM "someone" WHERE "owner" = $1"#,
        r#"DELETE FROM "photo" WHERE "person" = $1"#,
        r#"DELETE FROM "source" WHERE "person" = $1"#,
        r#"DELETE FROM "sight" WHERE "person" = $1"#,
        r#"DELETE FROM "audit" WHERE "person" = $1"#,
    ] {
        statement(table).bind(gone.person().to_owned()).execute()?;
    }
    Ok(())
}
