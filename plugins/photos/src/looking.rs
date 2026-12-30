use std::time::Duration;

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use crate::eyes::{self, Picture};
use crate::knowledge::PIECE;
use crate::{consent, grouping, indexing, open, people, ruling};

const CLAIM: Duration = Duration::from_secs(300);
pub const MOST_TRIES: i32 = 3;
const AT_NIGHT: i64 = 500;
const MOST_CLOSED: usize = 100;
const LARGEST: i64 = 24 * 1024 * 1024;

#[data]
#[derive(Clone)]
pub struct Task {
    pub photo: i64,
    pub person: String,
    pub file: String,
    pub version: String,
}

#[data]
pub struct Seen {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
    pub traits: Vec<f32>,
}

impl Seen {
    pub fn new(face: &eyes::Face, picture: &Picture, traits: Vec<f32>) -> Self {
        let part = |place: f32, side: usize| f64::from(place) / side as f64;
        Self {
            left: part(face.left, picture.width),
            top: part(face.top, picture.height),
            width: part(face.width, picture.width),
            height: part(face.height, picture.height),
            traits,
        }
    }
}

pub fn claim() -> Result<Option<Task>> {
    if !ruling::has_faces()? {
        return Ok(None);
    }
    for _ in 0..MOST_CLOSED {
        let Some(task) = next()? else {
            return Ok(None);
        };
        if open::is_for(&task.person, &task.file)? {
            return Ok(Some(task));
        }
        put_one_aside(task.photo)?;
    }
    Ok(None)
}

fn next() -> Result<Option<Task>> {
    let night = ruling::night()?;
    let now = Timestamp::now();
    let found: Option<(i64, String, String, String)> = statement(
        r#"SELECT "photo"."id", "photo"."person", "photo"."file", "photo"."version"
           FROM "photo" JOIN "consent" ON "consent"."person" = "photo"."person"
           LEFT JOIN "looked" ON "looked"."photo" = "photo"."id"
           WHERE "photo"."state" = 'read' AND "photo"."gone" IS NULL AND "photo"."media_type" = 'image/jpeg'
             AND "photo"."size" <= $1
             AND ("looked"."id" IS NULL OR "looked"."version" <> "photo"."version"
                  OR ("looked"."due" <= $2 AND "looked"."tries" < $3))
             AND ($4 OR ("photo"."single" AND "photo"."id" > "consent"."last")
                  OR CASE WHEN $5 < $6
                     THEN extract(hour FROM $2 AT TIME ZONE "consent"."zone") >= $5
                          AND extract(hour FROM $2 AT TIME ZONE "consent"."zone") < $6
                     ELSE extract(hour FROM $2 AT TIME ZONE "consent"."zone") >= $5
                          OR extract(hour FROM $2 AT TIME ZONE "consent"."zone") < $6 END)
           ORDER BY "photo"."taken" DESC, "photo"."id" LIMIT 1
           FOR UPDATE OF "photo" SKIP LOCKED"#,
    )
    .bind(LARGEST)
    .bind(now)
    .bind(MOST_TRIES)
    .bind(night.is_none())
    .bind(night.as_ref().map_or(0, |night| night.from))
    .bind(night.as_ref().map_or(0, |night| night.to))
    .one()?;
    let Some((photo, person, file, version)) = found else {
        return Ok(None);
    };
    statement(
        r#"INSERT INTO "looked" ("photo", "version", "tries", "due") VALUES ($1, $2, 1, $3)
           ON CONFLICT ("photo") DO UPDATE SET "due" = excluded."due", "version" = excluded."version",
             "tries" = CASE WHEN "looked"."version" = excluded."version"
                            THEN "looked"."tries" + 1 ELSE 1 END"#,
    )
    .bind(photo)
    .bind(version.clone())
    .bind(now.plus(CLAIM))
    .execute()?;
    Ok(Some(Task {
        photo,
        person,
        file,
        version,
    }))
}

pub fn put_back() -> Result<()> {
    statement(
        r#"UPDATE "looked" SET "tries" = $1 WHERE "id" IN (
               SELECT "id" FROM "looked" WHERE "due" <= $2 AND "tries" > $1
               ORDER BY "due", "id" LIMIT $3)"#,
    )
    .bind(MOST_TRIES - 1)
    .bind(Timestamp::now())
    .bind(AT_NIGHT)
    .execute()?;
    Ok(())
}

pub fn put_aside(file: &str) -> Result<()> {
    statement(
        r#"UPDATE "looked" SET "tries" = 0, "due" = $1 WHERE "due" IS NOT NULL
           AND "photo" IN (SELECT "id" FROM "photo" WHERE "file" = $2)"#,
    )
    .bind(Timestamp::now())
    .bind(file.to_owned())
    .execute()?;
    indexing::hide(file)
}

fn put_one_aside(photo: i64) -> Result<()> {
    statement(
        r#"UPDATE "looked" SET "tries" = 0, "due" = $1
           WHERE "due" IS NOT NULL AND "photo" = $2"#,
    )
    .bind(Timestamp::now())
    .bind(photo)
    .execute()?;
    indexing::hide_one(photo)
}

pub fn piece(file: &str, number: u64) -> Result<String> {
    let blob = files::open(file)?;
    let at = number * u64::from(PIECE);
    if at >= blob.size {
        return Ok(String::new());
    }
    Ok(STANDARD.encode(blob.read(at, PIECE)?))
}

pub fn keep(task: &Task, faces: Vec<Seen>) -> Result<()> {
    if !consent::holds(&task.person)? {
        return Ok(());
    }
    if !open::is_for(&task.person, &task.file)? {
        return put_one_aside(task.photo);
    }
    let done = statement(
        r#"UPDATE "looked" SET "due" = NULL WHERE "photo" = $1 AND "version" = $2
           AND EXISTS (SELECT 1 FROM "photo" WHERE "id" = $1 AND "version" = $2)"#,
    )
    .bind(task.photo)
    .bind(task.version.clone())
    .execute()?;
    if done == 0 {
        return Ok(());
    }
    grouping::take_in(task, faces)?;
    acloud::live::changed(people::subject(&task.person))
}
