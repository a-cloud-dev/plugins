use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

const KINDS: &[&str] = &[
    "header",
    "headerSets",
    "language",
    "measure",
    "watermark",
    "watermarkSets",
];
const LONGEST: usize = 100_000;

#[derive(Table)]
#[table(unique(person, kind))]
pub struct Habit {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub kind: String,
    pub settings: String,
}

pub fn kept() -> Result<BTreeMap<String, String>> {
    let found = Habit::query().filter(Habit::PERSON.eq(me()?.id)).all()?;
    Ok(found
        .into_iter()
        .map(|habit| (habit.kind, habit.settings))
        .collect())
}

pub fn keep(kind: &str, settings: &str) -> Result<()> {
    if !KINDS.contains(&kind) || settings.is_empty() || settings.len() > LONGEST {
        return Err(Error::invalid("these settings cannot be kept"));
    }
    statement(
        r#"INSERT INTO "habit" ("person", "kind", "settings") VALUES ($1, $2, $3)
           ON CONFLICT ("person", "kind") DO UPDATE SET "settings" = excluded."settings""#,
    )
    .bind(me()?.id)
    .bind(kind.to_owned())
    .bind(settings.to_owned())
    .execute()?;
    Ok(())
}

pub fn person_gone(person: &str) -> Result<()> {
    statement(r#"DELETE FROM "habit" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}
