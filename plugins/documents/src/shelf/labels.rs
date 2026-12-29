use acloud::db::statement;
use acloud::prelude::*;

use crate::folded::folded;

const LONGEST: usize = 100;
const MOST: i64 = 2_000;

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Sender,
    Kind,
    Tag,
}

impl Group {
    fn name(self) -> &'static str {
        match self {
            Self::Sender => "sender",
            Self::Kind => "kind",
            Self::Tag => "tag",
        }
    }
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    pub id: i64,
    pub name: String,
}

#[data]
#[derive(Clone, Debug, Default)]
#[serde(default)]
pub struct Fields {
    pub sender: Option<String>,
    pub kind: Option<String>,
    pub date: Option<String>,
}

pub struct Groups {
    pub senders: Vec<Named>,
    pub kinds: Vec<Named>,
    pub tags: Vec<Named>,
}

pub fn groups(person: &str) -> Result<Groups> {
    let rows: Vec<(i64, String, String)> = statement(
        r#"SELECT "id", "sort", "name" FROM "label" WHERE "person" = $1 ORDER BY "folded""#,
    )
    .bind(person.to_owned())
    .rows()?;
    let of = |group: Group| {
        let mine = rows.iter().filter(|(_, sort, _)| sort == group.name());
        mine.map(|(id, _, name)| Named {
            id: *id,
            name: name.clone(),
        })
        .collect()
    };
    Ok(Groups {
        senders: of(Group::Sender),
        kinds: of(Group::Kind),
        tags: of(Group::Tag),
    })
}

fn label(person: &str, group: Group, name: &str) -> Result<Option<i64>> {
    let name = name.trim();
    if name.is_empty() {
        return Ok(None);
    }
    if name.chars().count() > LONGEST {
        return Err(Error::invalid("this name is too long"));
    }
    let known = statement(
        r#"SELECT "id" FROM "label" WHERE "person" = $1 AND "sort" = $2 AND "folded" = $3"#,
    )
    .bind(person.to_owned())
    .bind(group.name().to_owned())
    .bind(folded(name))
    .one::<(i64,)>()?;
    if let Some((id,)) = known {
        return Ok(Some(id));
    }
    let made = statement(
        r#"INSERT INTO "label" ("person", "sort", "name", "folded")
           SELECT $1, $2, $3, $4 WHERE (SELECT count(*) FROM "label" WHERE "person" = $1) < $5
           ON CONFLICT ("person", "sort", "folded") DO UPDATE SET "name" = excluded."name"
           RETURNING "id""#,
    )
    .bind(person.to_owned())
    .bind(group.name().to_owned())
    .bind(name.to_owned())
    .bind(folded(name))
    .bind(MOST)
    .one::<(i64,)>()?;
    made.map(|(id,)| Some(id))
        .ok_or_else(|| Error::invalid("there are too many names already"))
}

fn is_day(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let number = |at: usize, long: usize| {
        let part = parts.get(at).filter(|part| part.len() == long)?;
        part.parse::<u32>().ok()
    };
    let (Some(_), Some(month), Some(day), 3) =
        (number(0, 4), number(1, 2), number(2, 2), parts.len())
    else {
        return false;
    };
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

pub fn set_fields(ids: &[i64], fields: &Fields) -> Result<()> {
    let person = me()?.id;
    let ids = Json(ids.to_vec());
    if let Some(name) = &fields.sender {
        let sender = label(&person, Group::Sender, name)?;
        statement(
            r#"UPDATE "document" SET "sender" = $3 WHERE "person" = $1
               AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
        )
        .bind(person.clone())
        .bind(ids.clone())
        .bind(sender)
        .execute()?;
    }
    if let Some(name) = &fields.kind {
        let kind = label(&person, Group::Kind, name)?;
        statement(
            r#"UPDATE "document" SET "kind" = $3 WHERE "person" = $1
               AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
        )
        .bind(person.clone())
        .bind(ids.clone())
        .bind(kind)
        .execute()?;
    }
    if let Some(date) = &fields.date {
        let date = Some(date.clone()).filter(|date| !date.is_empty());
        if date.as_deref().is_some_and(|date| !is_day(date)) {
            return Err(Error::invalid("this is no date"));
        }
        statement(
            r#"UPDATE "document" SET "date" = $3 WHERE "person" = $1
               AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
        )
        .bind(person)
        .bind(ids)
        .bind(date)
        .execute()?;
    }
    Ok(())
}

pub fn tag(ids: &[i64], name: &str, is_on: bool) -> Result<()> {
    let person = me()?.id;
    let Some(label) = label(&person, Group::Tag, name)? else {
        return Err(Error::invalid("a tag needs a name"));
    };
    let text = if is_on {
        r#"INSERT INTO "tagged" ("document", "label")
           SELECT d."id", $3 FROM "document" d WHERE d."person" = $1
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)
           ON CONFLICT ("document", "label") DO NOTHING"#
    } else {
        r#"DELETE FROM "tagged" WHERE "label" = $3 AND "document" IN (
               SELECT d."id" FROM "document" d WHERE d."person" = $1
                 AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e))"#
    };
    statement(text)
        .bind(person)
        .bind(Json(ids.to_vec()))
        .bind(label)
        .execute()
        .map(|_| ())
}

pub fn change_label(id: i64, name: &str) -> Result<()> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > LONGEST {
        return Err(Error::invalid("a name has 1 to 100 letters"));
    }
    let person = me()?.id;
    let taken = statement(
        r#"SELECT count(*) FROM "label" a JOIN "label" b
               ON b."person" = a."person" AND b."sort" = a."sort" AND b."id" <> a."id"
           WHERE a."id" = $1 AND a."person" = $2 AND b."folded" = $3"#,
    )
    .bind(id)
    .bind(person.clone())
    .bind(folded(name))
    .one::<(i64,)>()?;
    if taken.is_some_and(|(count,)| count > 0) {
        return Err(Error::invalid("this name is there already"));
    }
    statement(r#"UPDATE "label" SET "name" = $3, "folded" = $4 WHERE "id" = $1 AND "person" = $2"#)
        .bind(id)
        .bind(person)
        .bind(name.to_owned())
        .bind(folded(name))
        .execute()
        .map(|_| ())
}

pub fn drop_label(id: i64) -> Result<()> {
    let person = me()?.id;
    statement(
        r#"UPDATE "document" SET "sender" = CASE WHEN "sender" = $1 THEN NULL ELSE "sender" END,
               "kind" = CASE WHEN "kind" = $1 THEN NULL ELSE "kind" END
           WHERE "person" = $2 AND ("sender" = $1 OR "kind" = $1)"#,
    )
    .bind(id)
    .bind(person.clone())
    .execute()?;
    statement(r#"DELETE FROM "label" WHERE "id" = $1 AND "person" = $2"#)
        .bind(id)
        .bind(person)
        .execute()
        .map(|_| ())
}
