use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::{talk, work};

const MOST_EACH: i64 = 20;
const MOST_THINGS: usize = 2_000;
const LONGEST_THING: usize = 64;
const LONGEST_QUESTION: usize = 200;
const MOST_KEPT: i64 = 20;
const MOST_RESULTS: i64 = 2_000;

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

type Row = (Id, String, i64, Json<Vec<String>>, Option<Timestamp>);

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
    })?;
    forget_old(&entry.id)?;
    acloud::live::changed(talk::subject(&entry.id))
}

fn is_name(thing: &str) -> bool {
    !thing.is_empty() && thing.len() <= LONGEST_THING
}

fn end_all(file: &str) -> Result<()> {
    statement(
        r#"UPDATE "ballot" SET "ended_at" = $2 WHERE "file" = $1 AND "ended_at" IS NULL"#,
    )
    .bind(file.to_owned())
    .bind(Timestamp::now())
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

type Results = BTreeMap<i64, (i64, Vec<Counted>)>;

fn results(file: &str) -> Result<Results> {
    let rows: Vec<(Id, String, i64, i64)> = statement(
        r#"SELECT v."ballot", v."thing", sum(v."count")::bigint AS "votes",
                  (SELECT count(DISTINCT "person") FROM "vote" WHERE "ballot" = v."ballot")
           FROM "vote" v JOIN "ballot" b ON b."id" = v."ballot"
           WHERE b."file" = $1 AND b."ended_at" IS NOT NULL
           GROUP BY v."ballot", v."thing"
           ORDER BY v."ballot" DESC, "votes" DESC, v."thing" LIMIT $2"#,
    )
    .bind(file.to_owned())
    .bind(MOST_RESULTS)
    .rows()?;
    let mut all = Results::new();
    for (ballot, thing, count, people) in rows {
        let one = all.entry(ballot.get()).or_insert((people, Vec::new()));
        one.1.push(Counted { thing, count });
    }
    Ok(all)
}

pub fn shown(file: &str, person: &str) -> Result<Vec<Voting>> {
    let rows: Vec<Row> = statement(
        r#"SELECT "id", "question", "each",
                  CASE WHEN "ended_at" IS NULL THEN "things" ELSE '[]'::jsonb END, "ended_at"
           FROM "ballot" WHERE "file" = $1 ORDER BY "id" DESC LIMIT $2"#,
    )
    .bind(file.to_owned())
    .bind(MOST_KEPT)
    .rows()?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let mut results = results(file)?;
    let votings = rows.into_iter().map(|(id, question, each, things, ended)| {
        let mine = if ended.is_none() {
            given(id, person)?
        } else {
            Vec::new()
        };
        let (people, results) = results.remove(&id.get()).unwrap_or_default();
        Ok(Voting {
            id,
            question,
            each,
            things: things.0,
            mine,
            ended,
            results,
            people,
        })
    });
    votings.collect()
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
