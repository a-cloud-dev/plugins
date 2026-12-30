use std::collections::HashMap;

use acloud::db;
use acloud::prelude::*;

const AT_ONCE: usize = 250;
const READ: &str = r#"SELECT "person", "title", "department" FROM "profile"
    WHERE "chart" = $1 AND "person" IN (SELECT jsonb_array_elements_text($2))"#;
const WRITE: &str = r#"INSERT INTO "profile" ("chart", "person", "title", "department")
    SELECT $1, "one"->>'person', "one"->>'title', "one"->>'department'
    FROM jsonb_array_elements($2) AS "one"
    ON CONFLICT ("tenant", "chart", "person")
    DO UPDATE SET "title" = excluded."title", "department" = excluded."department""#;

#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Position {
    pub person: String,
    pub title: String,
    pub department: String,
}

pub fn of(chart: Id, people: &[String]) -> Result<HashMap<String, Position>> {
    let mut found = HashMap::with_capacity(people.len());
    for part in people.chunks(AT_ONCE) {
        let rows = db::statement(READ).bind(chart).bind(Json(part.to_vec()));
        for (person, title, department) in rows.rows::<(String, String, String)>()? {
            let position = Position {
                person: person.clone(),
                title,
                department,
            };
            found.insert(person, position);
        }
    }
    Ok(found)
}

pub fn set(chart: Id, positions: Vec<Position>) -> Result<()> {
    for part in positions.chunks(AT_ONCE) {
        db::statement(WRITE)
            .bind(chart)
            .bind(Json(part.to_vec()))
            .execute()?;
    }
    Ok(())
}

pub fn forget(person: &str) -> Result<()> {
    db::statement(r#"DELETE FROM "profile" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()
        .map(drop)
}
