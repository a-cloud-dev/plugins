use acloud::prelude::*;

use super::load;
use crate::access::{self, Level};
use crate::fail;
use crate::tables::Watcher;

pub fn of(issue: i64) -> Result<Vec<String>> {
    Ok(Watcher::query()
        .filter(Watcher::ISSUE_ID.eq(issue))
        .all()?
        .into_iter()
        .map(|w| w.user_id)
        .collect())
}

pub fn add(issue: i64, person: &str) -> Result<()> {
    acloud::db::statement(
        r#"INSERT INTO "watcher" ("issue_id", "user_id") VALUES ($1, $2) ON CONFLICT DO NOTHING"#,
    )
    .bind(issue)
    .bind(person.to_owned())
    .execute()?;
    Ok(())
}

pub fn set(issue: i64, person: Option<&str>, watching: bool) -> Result<()> {
    let person = match person.filter(|person| *person != access::person()) {
        Some(person) => {
            let project = load(issue, Level::Member)?.project.id.get();
            if watching && !access::may(project, person, Level::Viewer)? {
                return Err(fail::invalid(
                    "This person cannot see the project.",
                    "Diese Person kann das Projekt nicht sehen.",
                ));
            }
            person.to_owned()
        }
        None => {
            load(issue, Level::Viewer)?;
            access::person()
        }
    };
    if watching {
        return add(issue, &person);
    }
    acloud::db::statement(r#"DELETE FROM "watcher" WHERE "issue_id" = $1 AND "user_id" = $2"#)
        .bind(issue)
        .bind(person)
        .execute()?;
    Ok(())
}
