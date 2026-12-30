use acloud::db::statement;
use acloud::prelude::*;

use crate::source::fresh;

pub const INBOX: i64 = 1;

const BARE: &str = r#"SELECT EXISTS (SELECT 1 FROM "document" d JOIN "place" p ON p."id" = d."place"
           WHERE d."person" = $1 AND d."mark" IS NULL AND (NOT p."mixed" OR p."checked" > $2))
       OR EXISTS (SELECT 1 FROM "label" WHERE "person" = $1 AND "mark" IS NULL)
       OR EXISTS (SELECT 1 FROM "view" WHERE "person" = $1 AND "mark" IS NULL)"#;

const DOCUMENTS: &str = r#"UPDATE "document" SET "mark" = $2 + n."turn" FROM (
           SELECT d."id", row_number() OVER (ORDER BY d."id") AS "turn"
           FROM "document" d JOIN "place" p ON p."id" = d."place"
           WHERE d."person" = $1 AND d."mark" IS NULL AND (NOT p."mixed" OR p."checked" > $3)) n
       WHERE n."id" = "document"."id""#;

const LABELS: &str = r#"UPDATE "label" SET "mark" = $2 + n."turn" FROM (
           SELECT "id", row_number() OVER (ORDER BY "id") AS "turn" FROM "label"
           WHERE "person" = $1 AND "mark" IS NULL) n
       WHERE n."id" = "label"."id""#;

const VIEWS: &str = r#"UPDATE "view" SET "mark" = $2 + n."turn" FROM (
           SELECT "id", row_number() OVER (ORDER BY "id") AS "turn" FROM "view"
           WHERE "person" = $1 AND "mark" IS NULL) n
       WHERE n."id" = "view"."id""#;

pub fn mark(person: &str) -> Result<()> {
    let is_bare = statement(BARE)
        .bind(person.to_owned())
        .bind(fresh())
        .one::<(bool,)>()?;
    if !is_bare.is_some_and(|(is_bare,)| is_bare) {
        return Ok(());
    }
    let last = statement(
        r#"INSERT INTO "marks" ("person", "last") VALUES ($1, $2)
           ON CONFLICT ("person") DO UPDATE SET "last" = "marks"."last" RETURNING "last""#,
    )
    .bind(person.to_owned())
    .bind(INBOX)
    .one::<(i64,)>()?;
    let mut last = last.map_or(INBOX, |(last,)| last);
    let given = |marked: u64| i64::try_from(marked).unwrap_or_default();
    last += given(
        statement(DOCUMENTS)
            .bind(person.to_owned())
            .bind(last)
            .bind(fresh())
            .execute()?,
    );
    for text in [LABELS, VIEWS] {
        let marked = statement(text).bind(person.to_owned()).bind(last);
        last += given(marked.execute()?);
    }
    statement(r#"UPDATE "marks" SET "last" = $2 WHERE "person" = $1"#)
        .bind(person.to_owned())
        .bind(last)
        .execute()
        .map(|_| ())
}
