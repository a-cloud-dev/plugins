use std::collections::BTreeMap;
use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::Value;

const MOST_ROWS: i64 = 800;
const MOST_BYTES: i64 = 300 * 1024;
const MOST_SIGNS: i64 = 4_000;
const REGRET: Duration = Duration::from_secs(24 * 60 * 60);

#[derive(Table)]
#[table(index(file, created_at))]
pub struct Remark {
    pub id: Id,
    pub file: String,
    #[references(Remark, on_delete = cascade)]
    #[index]
    pub parent: Option<Id>,
    #[person(stays)]
    pub author: String,
    pub body: Json<Value>,
    pub spot: Json<Spot>,
    pub created_at: Timestamp,
    pub edited_at: Option<Timestamp>,
    pub done_at: Option<Timestamp>,
    #[index]
    pub deleted_at: Option<Timestamp>,
    #[person(stays)]
    pub deleted_by: Option<String>,
}

#[derive(Table)]
#[table(unique(remark, person, sign))]
pub struct Reaction {
    pub id: Id,
    #[references(Remark, on_delete = cascade)]
    pub remark: Id,
    #[index]
    #[person(goes)]
    pub person: String,
    pub sign: String,
}

#[data]
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub thing: Option<String>,
    pub across: f64,
    pub down: f64,
}

#[data]
#[derive(Clone)]
pub struct Given {
    pub sign: String,
    pub count: i64,
    pub mine: bool,
    pub people: Vec<String>,
}

#[data]
pub struct Shown {
    pub id: Id,
    pub parent: Option<Id>,
    pub author: Option<String>,
    pub mine: bool,
    pub body: Value,
    pub spot: Spot,
    pub created_at: Timestamp,
    pub edited: bool,
    pub done: bool,
    pub reactions: Vec<Given>,
}

type Row = (
    Id,
    Option<Id>,
    String,
    Json<Value>,
    Json<Spot>,
    Timestamp,
    bool,
    bool,
);

pub fn find(id: Id) -> Result<Remark> {
    Remark::find(id)?
        .filter(|one| one.deleted_at.is_none())
        .ok_or_else(Error::not_found)
}

fn rows(file: &str) -> Result<Vec<Row>> {
    statement(
        r#"SELECT "id", "parent", "author", "body", "spot", "created_at", "edited", "done" FROM (
               SELECT "id", "parent", "author", "body", "spot", "created_at",
                      "edited_at" IS NOT NULL AS "edited", "done_at" IS NOT NULL AS "done",
                      sum(octet_length("body"::text) + 400) OVER
                          (ORDER BY coalesce("parent", "id") DESC, "id") AS "size"
               FROM "remark" WHERE "file" = $1 AND "deleted_at" IS NULL) one
           WHERE "size" <= $2 ORDER BY "id" LIMIT $3"#,
    )
    .bind(file.to_owned())
    .bind(MOST_BYTES)
    .bind(MOST_ROWS)
    .rows()
}

fn reactions(file: &str) -> Result<Vec<(Id, String, String)>> {
    statement(
        r#"SELECT g."remark", g."sign", g."person" FROM "reaction" g
           JOIN "remark" r ON r."id" = g."remark"
           WHERE r."file" = $1 AND r."deleted_at" IS NULL ORDER BY g."id" LIMIT $2"#,
    )
    .bind(file.to_owned())
    .bind(MOST_SIGNS)
    .rows()
}

pub fn has_older(file: &str) -> Result<bool> {
    let found: Option<(i64,)> =
        statement(r#"SELECT count(*) FROM "remark" WHERE "file" = $1 AND "deleted_at" IS NULL"#)
            .bind(file.to_owned())
            .one()?;
    let shown = i64::try_from(rows(file)?.len())?;
    Ok(found.is_some_and(|(count,)| count > shown))
}

pub fn change(id: Id, body: Value) -> Result<()> {
    statement(r#"UPDATE "remark" SET "body" = $2, "edited_at" = $3 WHERE "id" = $1 AND "deleted_at" IS NULL"#)
        .bind(id)
        .bind(Json(body))
        .bind(Timestamp::now())
        .execute()?;
    Ok(())
}

pub fn finish(id: Id, at: Option<Timestamp>) -> Result<()> {
    statement(r#"UPDATE "remark" SET "done_at" = $2 WHERE "id" = $1 AND "deleted_at" IS NULL"#)
        .bind(id)
        .bind(at)
        .execute()?;
    Ok(())
}

pub fn count(file: &str) -> Result<i64> {
    let found: Option<(i64,)> = statement(r#"SELECT count(*) FROM "remark" WHERE "file" = $1"#)
        .bind(file.to_owned())
        .one()?;
    Ok(found.map_or(0, |(count,)| count))
}

fn names(ids: impl Iterator<Item = String>) -> Result<BTreeMap<String, String>> {
    let mut wanted: Vec<String> = ids.collect();
    wanted.sort();
    wanted.dedup();
    let people = acloud::people(&wanted)?;
    Ok(people.into_iter().map(|one| (one.id, one.name)).collect())
}

fn together(
    given: Vec<(Id, String, String)>,
    names: &BTreeMap<String, String>,
    me: &str,
) -> BTreeMap<i64, Vec<Given>> {
    let mut all: BTreeMap<i64, Vec<Given>> = BTreeMap::new();
    for (remark, sign, person) in given {
        let signs = all.entry(remark.get()).or_default();
        let at = signs.iter().position(|one| one.sign == sign);
        let at = at.unwrap_or_else(|| {
            signs.push(Given {
                sign,
                count: 0,
                mine: false,
                people: Vec::new(),
            });
            signs.len() - 1
        });
        signs[at].count += 1;
        signs[at].mine |= person == me;
        signs[at].people.extend(names.get(&person).cloned());
    }
    all
}

pub fn shown(file: &str, me: &str) -> Result<Vec<Shown>> {
    let rows = rows(file)?;
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let given = reactions(file)?;
    let authors = rows.iter().map(|row| row.2.clone());
    let names = names(authors.chain(given.iter().map(|one| one.2.clone())))?;
    let mut signs = together(given, &names, me);
    let shown = rows.into_iter().map(|row| Shown {
        id: row.0,
        parent: row.1,
        author: names.get(&row.2).cloned(),
        mine: row.2 == me,
        body: row.3.0,
        spot: row.4.0,
        created_at: row.5,
        edited: row.6,
        done: row.7,
        reactions: signs.remove(&row.0.get()).unwrap_or_default(),
    });
    Ok(shown.collect())
}

pub fn people_in(thread: Id) -> Result<Vec<String>> {
    let rows: Vec<(String,)> = statement(
        r#"SELECT DISTINCT "author" FROM "remark"
           WHERE ("id" = $1 OR "parent" = $1) AND "deleted_at" IS NULL"#,
    )
    .bind(thread)
    .rows()?;
    Ok(rows.into_iter().map(|(author,)| author).collect())
}

pub fn delete(id: Id, by: &str) -> Result<()> {
    statement(
        r#"UPDATE "remark" SET "deleted_at" = $2, "deleted_by" = $3
           WHERE ("id" = $1 OR "parent" = $1) AND "deleted_at" IS NULL"#,
    )
    .bind(id)
    .bind(Timestamp::now())
    .bind(by.to_owned())
    .execute()?;
    Ok(())
}

pub fn bring_back(one: &Remark) -> Result<()> {
    statement(
        r#"UPDATE "remark" SET "deleted_at" = NULL, "deleted_by" = NULL
           WHERE ("id" = $1 OR "parent" = $1) AND "deleted_at" = $2"#,
    )
    .bind(one.id)
    .bind(one.deleted_at)
    .execute()?;
    Ok(())
}

pub fn react(remark: Id, person: &str, sign: &str, given: bool) -> Result<()> {
    let change = if given {
        statement(
            r#"INSERT INTO "reaction" ("remark", "person", "sign") VALUES ($1, $2, $3)
               ON CONFLICT ("remark", "person", "sign") DO NOTHING"#,
        )
    } else {
        statement(r#"DELETE FROM "reaction" WHERE "remark" = $1 AND "person" = $2 AND "sign" = $3"#)
    };
    change
        .bind(remark)
        .bind(person.to_owned())
        .bind(sign.to_owned())
        .execute()?;
    Ok(())
}

pub fn signs_on(remark: Id) -> Result<i64> {
    let found: Option<(i64,)> =
        statement(r#"SELECT count(DISTINCT "sign") FROM "reaction" WHERE "remark" = $1"#)
            .bind(remark)
            .one()?;
    Ok(found.map_or(0, |(count,)| count))
}

pub fn forget_deleted() -> Result<()> {
    statement(r#"DELETE FROM "remark" WHERE "deleted_at" < $1"#)
        .bind(Timestamp::now().minus(REGRET))
        .execute()?;
    Ok(())
}

pub fn file_gone(file: &str) -> Result<()> {
    statement(r#"DELETE FROM "remark" WHERE "file" = $1"#)
        .bind(file.to_owned())
        .execute()?;
    Ok(())
}

pub fn person_gone(person: &str) -> Result<()> {
    statement(r#"DELETE FROM "reaction" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use acloud::serde_json::json;
    use acloud::testing::TestApp;

    use super::*;

    fn made() -> Result<Remark> {
        Remark::insert(NewRemark {
            file: "7".to_owned(),
            parent: None,
            author: "1".to_owned(),
            body: Json(json!("first")),
            spot: Json(Spot::default()),
            created_at: Timestamp::now(),
            edited_at: None,
            done_at: None,
            deleted_at: None,
            deleted_by: None,
        })
    }

    #[test]
    fn a_change_that_comes_late_touches_no_deleted_comment() -> Result<()> {
        TestApp::start(env!("CARGO_MANIFEST_DIR"))?.run(|| {
            let id = made()?.id;
            delete(id, "1")?;
            change(id, json!("late"))?;
            finish(id, Some(Timestamp::now()))?;

            let after = Remark::find(id)?.ok_or_else(Error::not_found)?;
            assert_eq!(after.body.0, json!("first"));
            assert!(after.deleted_at.is_some() && after.done_at.is_none());
            Ok(())
        })
    }

    #[test]
    fn it_is_said_when_there_are_older_comments_than_fit() -> Result<()> {
        TestApp::start(env!("CARGO_MANIFEST_DIR"))?.run(|| {
            made()?;
            let before = has_older("7")?;
            (0..MOST_ROWS).try_for_each(|_| made().map(drop))?;
            assert_eq!((before, has_older("7")?), (false, true));
            Ok(())
        })
    }
}
