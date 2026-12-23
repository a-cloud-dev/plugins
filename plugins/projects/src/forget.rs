use acloud::prelude::*;

const FORGET: [&str; 6] = [
    r#"UPDATE "issue" SET "assignee_id" = NULL WHERE "assignee_id" = $1"#,
    r#"UPDATE "issue" SET "reporter_id" = NULL WHERE "reporter_id" = $1"#,
    r#"UPDATE "project" SET "lead_id" = NULL WHERE "lead_id" = $1"#,
    r#"DELETE FROM "watcher" WHERE "user_id" = $1"#,
    r#"DELETE FROM "project_star" WHERE "user_id" = $1"#,
    r#"DELETE FROM "issue_view" WHERE "user_id" = $1"#,
];

const FORGET_MORE: [&str; 9] = [
    r#"DELETE FROM "project_person" WHERE "user_id" = $1"#,
    r#"UPDATE "goal" SET "owner_id" = NULL WHERE "owner_id" = $1"#,
    r#"UPDATE "security_level" SET "people" = "people" - $1 WHERE "people" ? $1"#,
    r#"DELETE FROM "vote" WHERE "user_id" = $1"#,
    r#"DELETE FROM "reaction" WHERE "user_id" = $1"#,
    r#"DELETE FROM "quiet" WHERE "user_id" = $1"#,
    r#"DELETE FROM "reminder" WHERE "user_id" = $1"#,
    r#"DELETE FROM "gadget" WHERE "user_id" = $1"#,
    r#"DELETE FROM "dashboard" WHERE "owner_id" = $1"#,
];

pub fn person(person: &str) -> Result<()> {
    for text in FORGET.into_iter().chain(FORGET_MORE) {
        acloud::db::statement(text)
            .bind(person.to_owned())
            .execute()?;
    }
    Ok(())
}
