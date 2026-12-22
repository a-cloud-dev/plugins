use acloud::prelude::*;

use super::load;
use crate::access::{self, Level};
use crate::tables::Vote;

pub fn of(issue: i64) -> Result<Vec<String>> {
    Ok(Vote::query()
        .filter(Vote::ISSUE_ID.eq(issue))
        .all()?
        .into_iter()
        .map(|vote| vote.user_id)
        .collect())
}

pub fn set(issue: i64, voted: bool) -> Result<()> {
    load(issue, Level::Viewer)?;
    let text = if voted {
        r#"INSERT INTO "vote" ("issue_id", "user_id") VALUES ($1, $2) ON CONFLICT DO NOTHING"#
    } else {
        r#"DELETE FROM "vote" WHERE "issue_id" = $1 AND "user_id" = $2"#
    };
    acloud::db::statement(text)
        .bind(issue)
        .bind(access::person())
        .execute()?;
    Ok(())
}
