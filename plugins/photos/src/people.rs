use acloud::db::statement;
use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use crate::eyes::Group;
use crate::grouping::{self, Crowd};
use crate::sources::{self, Lost, Place, Reach};
use crate::{consent, looking, ruling};

const MOST: i64 = 300;
const FEW: i64 = 3;
const MOST_ASKED: usize = 600;
const MOST_NAME: usize = 100;

#[data]
#[derive(Clone)]
pub struct PersonRow {
    pub id: i64,
    pub name: String,
    pub hidden: bool,
    pub count: i64,
    pub photo: i64,
    pub file: String,
    pub version: String,
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

#[data]
pub struct Known {
    pub id: i64,
    pub name: String,
}

#[data]
pub struct Alike {
    pub one: PersonRow,
    pub other: PersonRow,
}

#[acloud::view]
pub struct People {
    pub on: bool,
    pub every: bool,
    pub waiting: i64,
    pub nightly: bool,
    pub people: Vec<PersonRow>,
    pub alike: Option<Alike>,
    pub sources: Vec<Place>,
}

type Row = (
    Id,
    String,
    bool,
    i64,
    Id,
    String,
    String,
    f64,
    f64,
    f64,
    f64,
);

fn rows(every: bool, lost: &Lost, only: &[i64]) -> Result<Vec<PersonRow>> {
    let rows: Vec<Row> = statement(
        r#"SELECT "id", "name", "hidden", "seen", "photo", "file", "version",
                  "left", "top", "width", "height" FROM (
               SELECT DISTINCT ON (s."id") s."id", s."name", s."hidden", p."id" AS "photo",
                      p."file", p."version", f."left", f."top", f."width", f."height",
                      count(*) OVER (PARTITION BY s."id") AS "seen"
               FROM "someone" s JOIN "face" f ON f."someone" = s."id"
               JOIN "photo" p ON p."id" = f."photo"
               WHERE s."owner" = $1 AND p."person" = $1 AND NOT p."archived" AND p."gone" IS NULL
                 AND p."id" NOT IN (SELECT cast(jsonb_array_elements_text($2 -> 'photos') AS bigint))
                 AND (jsonb_array_length($2 -> 'sources') = 0 OR EXISTS (
                     SELECT 1 FROM "within" w WHERE w."photo" = p."id" AND w."source" NOT IN (
                         SELECT cast(jsonb_array_elements_text($2 -> 'sources') AS bigint))))
                 AND (jsonb_array_length($6) = 0 OR s."id" IN (
                     SELECT cast(jsonb_array_elements_text($6) AS bigint)))
               ORDER BY s."id", f."width" * f."height" * p."width" * p."height" DESC) AS "all"
           WHERE $3 OR (NOT "hidden" AND ("name" <> '' OR "seen" >= $4))
           ORDER BY "hidden", "name" = '', "seen" DESC, "id" LIMIT $5"#,
    )
    .bind(me()?.id)
    .bind(Json(lost.clone()))
    .bind(every)
    .bind(FEW)
    .bind(MOST)
    .bind(Json(only.to_vec()))
    .rows()?;
    Ok(rows
        .into_iter()
        .map(
            |(id, name, hidden, count, photo, file, version, left, top, width, height)| PersonRow {
                id: id.get(),
                name,
                hidden,
                count,
                photo: photo.get(),
                file,
                version,
                left,
                top,
                width,
                height,
            },
        )
        .collect())
}

fn checked(every: bool, only: &[i64]) -> Result<(Vec<PersonRow>, Reach)> {
    sources::checked(|reach| {
        let rows = rows(every, &reach.lost, only)?;
        let files = rows.iter().map(|row| row.file.clone()).collect();
        Ok((rows, files))
    })
}

fn waiting(person: &str) -> Result<i64> {
    let count: Option<(i64,)> = statement(
        r#"SELECT count(*) FROM "photo" LEFT JOIN "looked" ON "looked"."photo" = "photo"."id"
           WHERE "photo"."person" = $1 AND "photo"."media_type" = 'image/jpeg'
             AND "photo"."state" <> 'odd' AND "photo"."gone" IS NULL
             AND ("looked"."id" IS NULL OR "looked"."version" <> "photo"."version"
                  OR ("looked"."due" IS NOT NULL AND "looked"."tries" < $2))"#,
    )
    .bind(person.to_owned())
    .bind(looking::MOST_TRIES)
    .one()?;
    Ok(count.unwrap_or_default().0)
}

fn closest(crowd: &Crowd, shown: &[PersonRow]) -> Option<(i64, i64)> {
    let is_shown = |group: &&Group| shown.iter().any(|row| row.id == group.id && !row.hidden);
    let groups: Vec<&Group> = crowd
        .groups()
        .iter()
        .filter(is_shown)
        .take(MOST_ASKED)
        .collect();
    let mut best: Option<(f32, i64, i64)> = None;
    for (at, one) in groups.iter().enumerate() {
        for other in &groups[at + 1..] {
            let likeness = one.likeness(other);
            if best.is_some_and(|(most, ..)| likeness <= most)
                || !one.may_be_same(other)
                || crowd.is_apart(one.id, other.id)
            {
                continue;
            }
            best = Some((likeness, one.id, other.id));
        }
    }
    best.map(|(_, one, other)| (one, other))
}

pub fn screen(every: bool) -> Result<Answer> {
    if !ruling::has_faces()? {
        return Err(Error::not_found());
    }
    let person = me()?.id;
    let on = consent::is_given(&person)?;
    let (people, reach) = if on {
        checked(every, &[])?
    } else {
        (Vec::new(), sources::reach()?)
    };
    let asked = match (on, every) {
        (true, false) => closest(&Crowd::of(&person)?, &people),
        _ => None,
    };
    let row = |id: i64| people.iter().find(|row| row.id == id).cloned();
    let alike = asked.and_then(|(one, other)| {
        Some(Alike {
            one: row(one)?,
            other: row(other)?,
        })
    });
    let files: Vec<(i64, String)> = people
        .iter()
        .map(|row| (row.photo, row.file.clone()))
        .collect();
    let answer = show(&People {
        on,
        every,
        waiting: if on && !reach.open.is_empty() {
            waiting(&person)?
        } else {
            0
        },
        nightly: ruling::night()?.is_some(),
        people,
        alike,
        sources: reach.open,
    })?;
    let answer = files.iter().fold(answer, |answer, (photo, file)| {
        answer.drive_file(&photo.to_string(), file, Presentation::Thumbnail)
    });
    Ok(answer.watch(subject(&person), &[]))
}

pub fn subject(person: &str) -> Subject {
    Subject::new("people", person)
}

pub fn one(id: i64) -> Result<PersonRow> {
    if !consent::is_given(&me()?.id)? {
        return Err(Error::not_found());
    }
    checked(true, &[id])?.0.pop().ok_or_else(Error::not_found)
}

pub fn known() -> Result<Vec<Known>> {
    if !ruling::has_faces()? {
        return Ok(Vec::new());
    }
    let rows: Vec<(Id, String)> = statement(
        r#"SELECT "id", "name" FROM "someone" WHERE "owner" = $1 AND "name" <> ''
           ORDER BY lower("name"), "id" LIMIT 300"#,
    )
    .bind(me()?.id)
    .rows()?;
    let known = rows.into_iter();
    Ok(known
        .map(|(id, name)| Known { id: id.get(), name })
        .collect())
}

fn changed(person: &str) -> Result<()> {
    acloud::live::changed(subject(person))?;
    acloud::live::changed(sources::subject(person))
}

fn own(ids: &[i64]) -> Result<String> {
    let person = consent::require()?;
    let held: Option<(i64,)> = statement(
        r#"SELECT count(*) FROM "someone" WHERE "owner" = $1
           AND "id" IN (SELECT cast(jsonb_array_elements_text($2) AS bigint))"#,
    )
    .bind(person.clone())
    .bind(Json(ids.to_vec()))
    .one()?;
    if usize::try_from(held.unwrap_or_default().0) == Ok(ids.len()) {
        Ok(person)
    } else {
        Err(Error::not_found())
    }
}

pub fn name(id: i64, name: &str) -> Result<()> {
    let person = own(&[id])?;
    let name = name.trim();
    if name.chars().count() > MOST_NAME {
        return Err(Error::invalid("a name has 100 characters at most"));
    }
    statement(r#"UPDATE "someone" SET "name" = $1 WHERE "id" = $2"#)
        .bind(name.to_owned())
        .bind(id)
        .execute()?;
    changed(&person)
}

pub fn hide(id: i64, on: bool) -> Result<()> {
    let person = own(&[id])?;
    statement(r#"UPDATE "someone" SET "hidden" = $1 WHERE "id" = $2"#)
        .bind(on)
        .bind(id)
        .execute()?;
    changed(&person)
}

pub fn join(into: i64, from: i64) -> Result<()> {
    if into == from {
        return Err(Error::invalid("choose two people"));
    }
    let person = own(&[into, from])?;
    statement(
        r#"UPDATE "someone" SET "name" = (SELECT "name" FROM "someone" WHERE "id" = $2)
           WHERE "id" = $1 AND "name" = ''"#,
    )
    .bind(into)
    .bind(from)
    .execute()?;
    Crowd::of(&person)?.join(into, from)?;
    changed(&person)
}

pub fn apart(one: i64, other: i64) -> Result<()> {
    let person = own(&[one, other])?;
    Crowd::of(&person)?.part(one, other)?;
    changed(&person)
}

pub fn without(id: i64, photos: &[i64]) -> Result<()> {
    if photos.len() > 100 {
        return Err(Error::invalid("choose 100 pictures at most"));
    }
    let person = own(&[id])?;
    grouping::take_out(&person, id, photos)?;
    changed(&person)
}
