use acloud::prelude::*;

use crate::tables::Status;
use crate::{access, dates};

const TOLD: &str = r#"INSERT INTO "activity" ("issue_id", "actor_id", "at", "field", "old_value", "new_value")
  SELECT i."id", $2, $3, 'status', $4, $5 FROM "issue" i WHERE i."status_id" = $1
  UNION ALL
  SELECT i."id", $2, $3, 'resolution', i."resolution", CASE WHEN $6 THEN 'Done' END
  FROM "issue" i WHERE i."status_id" = $1 AND (i."resolution" IS NOT NULL) <> $6"#;

const ENTERED: &str = r#"INSERT INTO "status_log" ("issue_id", "status_id", "category", "at")
  SELECT i."id", $2, $3, $4 FROM "issue" i WHERE i."status_id" = $1"#;

const MOVED: &str = r#"UPDATE "issue" SET "status_id" = $2, "updated_at" = $3,
    "resolution" = CASE WHEN $4 THEN coalesce("resolution", 'Done') END,
    "resolved_at" = CASE WHEN $4 THEN coalesce("resolved_at", $3) END
  WHERE "status_id" = $1"#;

pub fn all(from: &Status, to: &Status) -> Result<()> {
    let (old, new, now) = (from.id.get(), to.id.get(), dates::now());
    let is_done = to.category == "done";
    acloud::db::statement(TOLD)
        .bind(old)
        .bind(access::person())
        .bind(now)
        .bind(from.name.clone())
        .bind(to.name.clone())
        .bind(is_done)
        .execute()?;
    acloud::db::statement(ENTERED)
        .bind(old)
        .bind(new)
        .bind(to.category.clone())
        .bind(now)
        .execute()?;
    acloud::db::statement(MOVED)
        .bind(old)
        .bind(new)
        .bind(now)
        .bind(is_done)
        .execute()
        .map(drop)
}
