use acloud::db::statement;
use acloud::prelude::*;

const LONGEST_NAME: usize = 40;
const LARGEST_PICTURE: usize = 120_000;
const WIDEST: i32 = 1000;
const MOST: i64 = 8;

#[derive(Table)]
#[table(unique(person, name))]
pub struct Stamp {
    pub id: Id,
    #[person(goes)]
    pub person: String,
    pub name: String,
    pub picture: String,
    pub width: i32,
    pub height: i32,
    pub made: Timestamp,
}

#[data]
pub struct OwnStamp {
    pub name: String,
    pub picture: String,
    pub width: i32,
    pub height: i32,
}

impl OwnStamp {
    fn fits(&self) -> bool {
        let letters = self.name.chars().count();
        let sized = [self.width, self.height]
            .iter()
            .all(|side| (1..=WIDEST).contains(side));
        let written = self
            .picture
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"+/=".contains(&byte));
        sized
            && written
            && (1..=LONGEST_NAME).contains(&letters)
            && (1..=LARGEST_PICTURE).contains(&self.picture.len())
    }
}

pub fn kept() -> Result<Vec<OwnStamp>> {
    let found: Vec<Stamp> = statement(
        r#"SELECT "id", "person", "name", "picture", "width", "height", "made" FROM "stamp"
           WHERE "person" = $1 ORDER BY "made" DESC, "id" DESC LIMIT $2"#,
    )
    .bind(me()?.id)
    .bind(MOST)
    .rows()?;
    Ok(found
        .into_iter()
        .map(|stamp| OwnStamp {
            name: stamp.name,
            picture: stamp.picture,
            width: stamp.width,
            height: stamp.height,
        })
        .collect())
}

pub fn keep(stamp: OwnStamp) -> Result<()> {
    if !stamp.fits() {
        return Err(Error::invalid("this stamp cannot be kept"));
    }
    let person = me()?.id;
    statement(
        r#"INSERT INTO "stamp" ("person", "name", "picture", "width", "height", "made")
           VALUES ($1, $2, $3, $4, $5, $6)
           ON CONFLICT ("person", "name") DO UPDATE SET "picture" = excluded."picture",
           "width" = excluded."width", "height" = excluded."height", "made" = excluded."made""#,
    )
    .bind(person.clone())
    .bind(stamp.name)
    .bind(stamp.picture)
    .bind(stamp.width)
    .bind(stamp.height)
    .bind(Timestamp::now())
    .execute()?;
    statement(
        r#"DELETE FROM "stamp" WHERE "person" = $1 AND "id" NOT IN (
               SELECT "id" FROM "stamp" WHERE "person" = $1
               ORDER BY "made" DESC, "id" DESC LIMIT $2)"#,
    )
    .bind(person)
    .bind(MOST)
    .execute()?;
    Ok(())
}

pub fn forget(name: &str) -> Result<()> {
    statement(r#"DELETE FROM "stamp" WHERE "person" = $1 AND "name" = $2"#)
        .bind(me()?.id)
        .bind(name.to_owned())
        .execute()?;
    Ok(())
}

pub fn person_gone(person: &str) -> Result<()> {
    statement(r#"DELETE FROM "stamp" WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    Ok(())
}
