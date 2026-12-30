use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;

use crate::{open, sources, walking};

const CLAIM: Duration = Duration::from_secs(60);

type Audited = (Id, String, i64);

pub fn begin() -> Result<()> {
    statement(
        r#"INSERT INTO "audit" ("person", "after", "due")
           SELECT DISTINCT "person", cast(0 AS bigint), $1 FROM "source"
           ON CONFLICT ("person") DO NOTHING"#,
    )
    .bind(Timestamp::now())
    .execute()?;
    Ok(())
}

pub fn go_on() -> Result<bool> {
    let now = Timestamp::now();
    let claimed: Option<Audited> = statement(
        r#"UPDATE "audit" SET "due" = $1
           WHERE "id" = (SELECT "id" FROM "audit" WHERE "due" <= $2
                         ORDER BY "id" LIMIT 1 FOR UPDATE SKIP LOCKED)
           RETURNING "id", "person", "after""#,
    )
    .bind(now.plus(CLAIM))
    .bind(now)
    .one()?;
    let Some((id, person, after)) = claimed else {
        return Ok(false);
    };
    match page(&person, after) {
        Ok(Some(last)) => turn(id, last)?,
        Ok(None) => finish(id)?,
        Err(error) if walking::is_gone(&error) => {
            acloud::log::warn!("the files of a person could not be asked for: {error}");
            finish(id)?;
        }
        Err(error) => return Err(error),
    }
    Ok(true)
}

fn page(person: &str, after: i64) -> Result<Option<i64>> {
    let rows: Vec<(i64, String)> = statement(
        r#"SELECT "id", "file" FROM "photo" WHERE "person" = $1 AND "id" > $2
           ORDER BY "id" LIMIT $3"#,
    )
    .bind(person.to_owned())
    .bind(after)
    .bind(i64::try_from(open::AT_ONCE).unwrap_or(i64::MAX))
    .rows()?;
    let Some((last, _)) = rows.last() else {
        return Ok(None);
    };
    let last = *last;
    let (ids, files): (Vec<i64>, Vec<String>) = rows.into_iter().unzip();
    let open: Vec<String> = open::still(Some(person), &files)?.into_iter().collect();
    let hidden = statement(
        r#"UPDATE "photo" SET "gone" = now() WHERE "gone" IS NULL
           AND "id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))
           AND "file" NOT IN (SELECT jsonb_array_elements_text($2))"#,
    )
    .bind(Json(ids.clone()))
    .bind(Json(open.clone()))
    .execute()?;
    statement(
        r#"UPDATE "source" SET "again" = now() WHERE "again" IS NULL AND "id" IN (
               SELECT "within"."source" FROM "within"
               JOIN "photo" ON "photo"."id" = "within"."photo"
               WHERE "photo"."gone" IS NOT NULL
               AND "photo"."id" IN (SELECT cast(jsonb_array_elements_text($1) AS bigint))
               AND "photo"."file" IN (SELECT jsonb_array_elements_text($2)))"#,
    )
    .bind(Json(ids))
    .bind(Json(open))
    .execute()?;
    if hidden > 0 {
        acloud::live::changed(sources::subject(person))?;
    }
    Ok(Some(last))
}

fn turn(id: Id, last: i64) -> Result<()> {
    statement(r#"UPDATE "audit" SET "after" = $1, "due" = $2 WHERE "id" = $3"#)
        .bind(last)
        .bind(Timestamp::now())
        .bind(id)
        .execute()?;
    Ok(())
}

fn finish(id: Id) -> Result<()> {
    statement(r#"DELETE FROM "audit" WHERE "id" = $1"#)
        .bind(id)
        .execute()?;
    Ok(())
}
