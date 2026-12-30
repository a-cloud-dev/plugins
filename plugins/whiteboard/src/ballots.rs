use acloud::db::statement;
use acloud::prelude::*;

use crate::{talk, work};

const MOST_EACH: i64 = 20;
const MOST_THINGS: usize = 400;
const LONGEST_THING: usize = 64;
const LONGEST_QUESTION: usize = 200;
const MOST_KEPT: i64 = 20;

#[derive(Table)]
#[table(index(file, started_at))]
pub struct Ballot {
    pub id: Id,
    pub file: String,
    #[person(stays)]
    pub author: String,
    pub question: String,
    pub each: i64,
    pub things: Json<Vec<String>>,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    pub results: Json<Vec<Counted>>,
    pub people: i64,
}

#[derive(Table)]
#[table(unique(ballot, person, thing))]
pub struct Vote {
    pub id: Id,
    #[references(Ballot, on_delete = cascade)]
    pub ballot: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub thing: String,
    pub count: i64,
}

#[data]
#[derive(Clone)]
pub struct Counted {
    pub thing: String,
    pub count: i64,
}

#[data]
pub struct Voting {
    pub id: Id,
    pub question: String,
    pub each: i64,
    pub things: Vec<String>,
    pub mine: Vec<Counted>,
    pub ended: Option<Timestamp>,
    pub results: Vec<Counted>,
    pub people: i64,
}

#[data]
pub struct Asked {
    pub question: String,
    pub each: i64,
    pub things: Vec<String>,
}

pub fn begin(file: &str, asked: Asked) -> Result<()> {
    let entry = work::writable(file)?;
    let question = asked.question.trim();
    let fits = question.chars().count() <= LONGEST_QUESTION
        && (1..=MOST_EACH).contains(&asked.each)
        && (1..=MOST_THINGS).contains(&asked.things.len())
        && asked.things.iter().all(|one| is_name(one));
    if !fits {
        return Err(Error::invalid("this voting cannot be started"));
    }
    end_all(&entry.id)?;
    Ballot::insert(NewBallot {
        file: entry.id.clone(),
        author: me()?.id,
        question: question.to_owned(),
        each: asked.each,
        things: Json(asked.things),
        started_at: Timestamp::now(),
        ended_at: None,
        results: Json(Vec::new()),
        people: 0,
    })?;
    forget_old(&entry.id)?;
    acloud::live::changed(talk::subject(&entry.id))
}

fn is_name(thing: &str) -> bool {
    !thing.is_empty() && thing.len() <= LONGEST_THING
}

fn end_all(file: &str) -> Result<()> {
    let open: Vec<(Id,)> = statement(
        r#"SELECT "id" FROM "ballot" WHERE "file" = $1 AND "ended_at" IS NULL ORDER BY "id" FOR UPDATE"#,
    )
    .bind(file.to_owned())
    .rows()?;
    open.into_iter().try_for_each(|(id,)| count_up(id))
}

fn count_up(id: Id) -> Result<()> {
    let rows: Vec<(String, i64)> = statement(
        r#"SELECT "thing", sum("count")::bigint AS "votes" FROM "vote" WHERE "ballot" = $1
           GROUP BY "thing" ORDER BY "votes" DESC, "thing""#,
    )
    .bind(id)
    .rows()?;
    statement(
        r#"UPDATE "ballot" SET "ended_at" = $2, "results" = $3,
               "people" = (SELECT count(DISTINCT "person") FROM "vote" WHERE "ballot" = $1)
           WHERE "id" = $1"#,
    )
    .bind(id)
    .bind(Timestamp::now())
    .bind(Json(counted(rows)))
    .execute()?;
    statement(r#"DELETE FROM "vote" WHERE "ballot" = $1"#)
        .bind(id)
        .execute()?;
    Ok(())
}

fn forget_old(file: &str) -> Result<()> {
    statement(
        r#"DELETE FROM "ballot" WHERE "file" = $1 AND "id" NOT IN
               (SELECT "id" FROM "ballot" WHERE "file" = $1 ORDER BY "id" DESC LIMIT $2)"#,
    )
    .bind(file.to_owned())
    .bind(MOST_KEPT)
    .execute()?;
    Ok(())
}

fn held(id: Id) -> Result<Ballot> {
    let ballot = Ballot::find(id)?.ok_or_else(Error::not_found)?;
    work::openable(&ballot.file)?;
    Ok(ballot)
}

pub fn end(id: Id) -> Result<()> {
    let file = held(id)?.file;
    work::writable(&file)?;
    end_all(&file)?;
    acloud::live::changed(talk::subject(&file))
}

pub fn delete(id: Id) -> Result<()> {
    let ballot = held(id)?;
    work::writable(&ballot.file)?;
    statement(r#"DELETE FROM "ballot" WHERE "id" = $1"#)
        .bind(id)
        .execute()?;
    acloud::live::changed(talk::subject(&ballot.file))
}

pub fn vote(id: Id, thing: &str, count: i64) -> Result<()> {
    let ballot = held(id)?;
    let person = me()?.id;
    statement(r#"SELECT "id" FROM "ballot" WHERE "id" = $1 FOR UPDATE"#)
        .bind(id)
        .one::<(Id,)>()?;
    let is_open = Ballot::find(id)?.is_some_and(|one| one.ended_at.is_none());
    let others: i64 = given(id, &person)?
        .iter()
        .filter(|one| one.thing != thing)
        .map(|one| one.count)
        .sum();
    let fits = (0..=ballot.each).contains(&count) && others + count <= ballot.each;
    let is_asked = ballot.things.0.iter().any(|one| one == thing);
    if !is_open || !fits || !is_asked {
        return Err(Error::invalid("this vote cannot be taken"));
    }
    set(id, &person, thing, count)
}

fn set(id: Id, person: &str, thing: &str, count: i64) -> Result<()> {
    let change = if count == 0 {
        statement(
            r#"DELETE FROM "vote" WHERE "ballot" = $1 AND "person" = $2 AND "thing" = $3 AND $4 = 0"#,
        )
    } else {
        statement(
            r#"INSERT INTO "vote" ("ballot", "person", "thing", "count") VALUES ($1, $2, $3, $4)
               ON CONFLICT ("ballot", "person", "thing") DO UPDATE SET "count" = excluded."count""#,
        )
    };
    change
        .bind(id)
        .bind(person.to_owned())
        .bind(thing.to_owned())
        .bind(count)
        .execute()?;
    Ok(())
}

fn given(id: Id, person: &str) -> Result<Vec<Counted>> {
    let rows: Vec<(String, i64)> = statement(
        r#"SELECT "thing", "count" FROM "vote" WHERE "ballot" = $1 AND "person" = $2 ORDER BY "id""#,
    )
    .bind(id)
    .bind(person.to_owned())
    .rows()?;
    Ok(counted(rows))
}

fn counted(rows: Vec<(String, i64)>) -> Vec<Counted> {
    let rows = rows.into_iter();
    rows.map(|(thing, count)| Counted { thing, count })
        .collect()
}

pub fn shown(file: &str, person: &str) -> Result<Option<Voting>> {
    let newest: Option<(Id,)> =
        statement(r#"SELECT "id" FROM "ballot" WHERE "file" = $1 ORDER BY "id" DESC LIMIT 1"#)
            .bind(file.to_owned())
            .one()?;
    let Some(ballot) = newest.map(|(id,)| Ballot::find(id)).transpose()?.flatten() else {
        return Ok(None);
    };
    let is_open = ballot.ended_at.is_none();
    Ok(Some(Voting {
        id: ballot.id,
        question: ballot.question,
        each: ballot.each,
        things: if is_open { ballot.things.0 } else { Vec::new() },
        mine: if is_open {
            given(ballot.id, person)?
        } else {
            Vec::new()
        },
        ended: ballot.ended_at,
        results: ballot.results.0,
        people: ballot.people,
    }))
}

pub fn file_gone(file: &str) -> Result<()> {
    statement(r#"DELETE FROM "ballot" WHERE "file" = $1"#)
        .bind(file.to_owned())
        .execute()?;
    Ok(())
}

pub fn person_gone(person: &str) -> Result<()> {
    statement(r#"DELETE FROM "vote" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}
