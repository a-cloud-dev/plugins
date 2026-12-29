use acloud::db::statement;
use acloud::prelude::*;

use super::Wanted;

const LONGEST: usize = 60;
const MOST: i64 = 100;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub id: i64,
    pub name: String,
    pub wanted: Wanted,
}

pub fn views(person: &str) -> Result<Vec<Kept>> {
    let rows: Vec<(i64, String, Json<Wanted>)> = statement(
        r#"SELECT "id", "name", "wanted" FROM "view" WHERE "person" = $1 ORDER BY lower("name")"#,
    )
    .bind(person.to_owned())
    .rows()?;
    let kept = rows.into_iter().map(|(id, name, wanted)| Kept {
        id,
        name,
        wanted: wanted.0,
    });
    Ok(kept.collect())
}

pub fn keep_view(name: &str, wanted: Wanted) -> Result<i64> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > LONGEST {
        return Err(Error::invalid("a name has 1 to 60 letters"));
    }
    let wanted = Wanted {
        part: None,
        ..wanted
    };
    let kept = statement(
        r#"INSERT INTO "view" ("person", "name", "wanted")
           SELECT $1, $2, $3 WHERE (SELECT count(*) FROM "view" WHERE "person" = $1) < $4
           ON CONFLICT ("person", "name") DO UPDATE SET "wanted" = excluded."wanted"
           RETURNING "id""#,
    )
    .bind(me()?.id)
    .bind(name.to_owned())
    .bind(Json(wanted))
    .bind(MOST)
    .one::<(i64,)>()?;
    kept.map(|(id,)| id)
        .ok_or_else(|| Error::invalid("there are 100 views already"))
}

pub fn drop_view(id: i64) -> Result<()> {
    statement(r#"DELETE FROM "view" WHERE "id" = $1 AND "person" = $2"#)
        .bind(id)
        .bind(me()?.id)
        .execute()
        .map(|_| ())
}
