use acloud::prelude::*;

use crate::{access, dates};

const TOLD: &str = r#"INSERT INTO "activity" ("issue_id", "actor_id", "at", "field", "old_value", "new_value")
  SELECT i."id", $3, $4, 'fixVersions',
    (SELECT string_agg(f."name", ', ' ORDER BY f."id") FROM "issue_version" w JOIN "fix_version" f ON f."id" = w."version_id"
      WHERE w."issue_id" = i."id"),
    (SELECT string_agg(f."name", ', ' ORDER BY f."id") FROM "fix_version" f
      WHERE f."id" = $2 OR (f."id" <> $1 AND EXISTS (SELECT 1 FROM "issue_version" w WHERE w."issue_id" = i."id" AND w."version_id" = f."id")))
  FROM "issue" i JOIN "issue_version" v ON v."issue_id" = i."id"
  WHERE v."version_id" = $1 AND i."resolved_at" IS NULL AND i."archived_at" IS NULL"#;

const ADDED: &str = r#"INSERT INTO "issue_version" ("issue_id", "version_id")
  SELECT i."id", $2 FROM "issue" i JOIN "issue_version" v ON v."issue_id" = i."id"
  WHERE v."version_id" = $1 AND i."resolved_at" IS NULL AND i."archived_at" IS NULL
    AND NOT EXISTS (SELECT 1 FROM "issue_version" w WHERE w."issue_id" = i."id" AND w."version_id" = $2)"#;

const TOUCHED: &str = r#"UPDATE "issue" SET "updated_at" = $2
  WHERE "resolved_at" IS NULL AND "archived_at" IS NULL
    AND "id" IN (SELECT v."issue_id" FROM "issue_version" v WHERE v."version_id" = $1)"#;

const GONE: &str = r#"DELETE FROM "issue_version" WHERE "version_id" = $1
  AND "issue_id" IN (SELECT i."id" FROM "issue" i WHERE i."resolved_at" IS NULL AND i."archived_at" IS NULL)"#;

pub fn open(from: i64, to: i64) -> Result<()> {
    let now = dates::now();
    acloud::db::statement(TOLD)
        .bind(from)
        .bind(to)
        .bind(access::person())
        .bind(now)
        .execute()?;
    acloud::db::statement(ADDED).bind(from).bind(to).execute()?;
    acloud::db::statement(TOUCHED)
        .bind(from)
        .bind(now)
        .execute()?;
    acloud::db::statement(GONE).bind(from).execute().map(drop)
}
