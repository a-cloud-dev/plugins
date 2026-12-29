use std::time::Duration;

use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use crate::eyes::{self, Picture};
use crate::{consent, grouping, knowledge, people};

const CLAIM: Duration = Duration::from_secs(300);
const MOST_TRIES: i32 = 3;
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
    let now = Timestamp::now();
    let found: Option<(i64, String, String, String)> = statement(
        r#"SELECT "photo"."id", "photo"."person", "photo"."file", "photo"."version"
           FROM "photo" JOIN "consent" ON "consent"."person" = "photo"."person"
           LEFT JOIN "looked" ON "looked"."photo" = "photo"."id"
           WHERE "photo"."state" = 'read' AND "photo"."media_type" = 'image/jpeg'
             AND "photo"."size" <= $1
             AND ("looked"."id" IS NULL OR "looked"."version" <> "photo"."version"
                  OR ("looked"."due" <= $2 AND "looked"."tries" < $3))
           ORDER BY "photo"."taken" DESC, "photo"."id" LIMIT 1
           FOR UPDATE OF "photo" SKIP LOCKED"#,
    )
    .bind(LARGEST)
    .bind(now)
    .bind(MOST_TRIES)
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

pub fn piece(file: &str, number: u64) -> Result<String> {
    knowledge::piece_of(&files::open(file)?, number)
}

pub fn keep(task: &Task, faces: Vec<Seen>) -> Result<()> {
    if !consent::holds(&task.person)? {
        return Ok(());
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
