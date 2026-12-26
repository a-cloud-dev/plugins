use acloud::db;
use acloud::prelude::*;

use super::fault::{Fault, Outcome};
use super::now;
use super::tables::{Message, NewMessage};

const KEPT: i64 = 200;
const LARGEST: usize = 600 * 1024;

type Row = (Id, String, String, i32, i64);

pub struct Received {
    pub id: Id,
    pub name: String,
    pub method: String,
    pub size: i32,
    pub at: i64,
}

impl From<Row> for Received {
    fn from((id, name, method, size, at): Row) -> Self {
        Self {
            id,
            name,
            method,
            size,
            at,
        }
    }
}

pub fn leave_letter(person: &str, method: &str, uid: &str, data: String) -> Result<()> {
    if data.len() > LARGEST {
        return Ok(());
    }
    let at = now();
    Message::insert(NewMessage {
        person: person.to_owned(),
        name: format!("{at}-{}.ics", Uuid::random()),
        method: method.to_owned(),
        uid: uid.to_owned(),
        data,
        at,
    })?;
    db::statement(
        r#"DELETE FROM "message" WHERE "person" = $1 AND "id" NOT IN
             (SELECT "id" FROM "message" WHERE "person" = $1 ORDER BY "id" DESC LIMIT $2)"#,
    )
    .bind(person.to_owned())
    .bind(KEPT)
    .execute()
    .map(drop)
}

pub fn letters() -> Result<Vec<Received>> {
    let rows = db::statement(r#"SELECT "id", "name", "method", octet_length("data"), "at" FROM "message" WHERE "person" = $1 ORDER BY "id" LIMIT $2"#)
    .bind(me()?.id)
    .bind(KEPT)
    .rows::<Row>()?;
    Ok(rows.into_iter().map(Received::from).collect())
}

pub fn letter(name: &str) -> Outcome<Received> {
    let row = db::statement(r#"SELECT "id", "name", "method", octet_length("data"), "at" FROM "message" WHERE "person" = $1 AND "name" = $2"#)
        .bind(me()?.id)
        .bind(name.to_owned())
        .one::<Row>()?;
    row.map(Received::from).ok_or(Fault::NotFound)
}

pub fn letter_text(letter: &Received) -> Outcome<String> {
    let row = db::statement(r#"SELECT "data" FROM "message" WHERE "id" = $1 AND "person" = $2"#)
        .bind(letter.id)
        .bind(me()?.id)
        .one::<(String,)>()?;
    row.map(|(data,)| data).ok_or(Fault::NotFound)
}

pub fn drop_letter(name: &str) -> Outcome<()> {
    let removed = db::statement(r#"DELETE FROM "message" WHERE "person" = $1 AND "name" = $2"#)
        .bind(me()?.id)
        .bind(name.to_owned())
        .execute()?;
    if removed == 0 {
        return Err(Fault::NotFound);
    }
    Ok(())
}
