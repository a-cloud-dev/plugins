use std::collections::HashMap;

use acloud::db;
use acloud::prelude::*;

use crate::tables::Profile;

const AT_ONCE: usize = 250;
const READ: &str = r#"SELECT "person", "title", "department" FROM "profile"
    WHERE "chart" = $1 AND "person" IN (SELECT jsonb_array_elements_text($2))"#;
const WRITE: &str = r#"INSERT INTO "profile" ("chart", "person", "title", "department")
    SELECT $1, "one"->>'person', "one"->>'title', "one"->>'department'
    FROM jsonb_array_elements($2) AS "one"
    ON CONFLICT ("tenant", "chart", "person")
    DO UPDATE SET "title" = excluded."title", "department" = excluded."department""#;
const GONE: &str = r#"DELETE FROM "profile"
    WHERE "id" IN (SELECT jsonb_array_elements_text($1)::bigint)"#;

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

pub fn move_over(mut hand_over: impl FnMut(&[Position]) -> Result<()>) -> Result<usize> {
    let mut moved = 0;
    loop {
        let page = Page {
            offset: 0,
            limit: Page::MAX_LIMIT,
        };
        let rows = Profile::query().order_by("id").page(page).all()?;
        if rows.is_empty() {
            return Ok(moved);
        }
        let positions: Vec<Position> = rows
            .iter()
            .map(|row| Position {
                person: row.person.clone(),
                title: row.title.clone(),
                department: row.department.clone(),
            })
            .collect();
        hand_over(&positions)?;
        let ids: Vec<i64> = rows.iter().map(|row| row.id.get()).collect();
        db::statement(GONE).bind(Json(ids)).execute()?;
        moved += rows.len();
    }
}
