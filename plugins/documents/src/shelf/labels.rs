use acloud::db::statement;
use acloud::prelude::*;

use crate::facts::Class;
use crate::folded::folded;
use crate::order::ORDER;
use crate::parts;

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
    pub code: Option<Class>,
    pub parent: Option<i64>,
    pub colour: Option<String>,
    pub is_inbox: bool,
}

pub struct Groups {
    pub senders: Vec<Named>,
    pub kinds: Vec<Named>,
    pub tags: Vec<Named>,
}

type Row = (
    i64,
    String,
    String,
    Option<String>,
    Option<i64>,
    Option<String>,
    bool,
);

pub fn groups(person: &str) -> Result<Groups> {
    let rows: Vec<Row> = statement(
        r#"SELECT "id", "sort", "name", "code", "parent", "colour", "is_inbox"
           FROM "label" WHERE "person" = $1 ORDER BY "folded""#,
    )
    .bind(person.to_owned())
    .rows()?;
    let of = |group: Group| {
        let mine = rows.iter().filter(|(_, sort, ..)| sort == group.name());
        mine.map(|(id, _, name, code, parent, colour, is_inbox)| Named {
            id: *id,
            name: name.clone(),
            code: code.as_deref().and_then(Class::coded),
            parent: *parent,
            colour: colour.clone(),
            is_inbox: *is_inbox,
        })
        .collect()
    };
    Ok(Groups {
        senders: of(Group::Sender),
        kinds: of(Group::Kind),
        tags: of(Group::Tag),
    })
}

pub fn folded_names(person: &str, group: Group) -> Result<Vec<(i64, String)>> {
    statement(r#"SELECT "id", "folded" FROM "label" WHERE "person" = $1 AND "sort" = $2"#)
        .bind(person.to_owned())
        .bind(group.name().to_owned())
        .rows()
}

pub fn label(person: &str, group: Group, name: &str) -> Result<Option<i64>> {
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
    match Class::named(name).filter(|_| group == Group::Kind) {
        Some(class) => built_in(person, class).map(Some),
        None => make(person, group, name, &folded(name), None).map(Some),
    }
}

pub fn built_in(person: &str, class: Class) -> Result<i64> {
    let code = class.name();
    let known = statement(
        r#"SELECT "id" FROM "label" WHERE "person" = $1 AND "sort" = 'kind' AND "code" = $2"#,
    )
    .bind(person.to_owned())
    .bind(code.to_owned())
    .one::<(i64,)>()?;
    match known {
        Some((id,)) => Ok(id),
        None => make(person, Group::Kind, "", &format!(":{code}"), Some(code)),
    }
}

fn make(person: &str, group: Group, name: &str, folded: &str, code: Option<&str>) -> Result<i64> {
    let made = statement(
        r#"INSERT INTO "label" ("person", "sort", "name", "folded", "code")
           SELECT $1, $2, $3, $4, $6::text WHERE (SELECT count(*) FROM "label" WHERE "person" = $1) < $5
           ON CONFLICT ("person", "sort", "folded") DO UPDATE SET "name" = excluded."name"
           RETURNING "id""#,
    )
    .bind(person.to_owned())
    .bind(group.name().to_owned())
    .bind(name.to_owned())
    .bind(folded.to_owned())
    .bind(MOST)
    .bind(code.map(str::to_owned))
    .one::<(i64,)>()?;
    made.map(|(id,)| id)
        .ok_or_else(|| Error::invalid("there are too many names already"))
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
           WHERE a."id" = $1 AND a."person" = $2 AND (b."folded" = $3
               OR (a."sort" = 'kind' AND b."name" = '' AND b."code" = $4))"#,
    )
    .bind(id)
    .bind(person.clone())
    .bind(folded(name))
    .bind(Class::named(name).map(|class| class.name().to_owned()))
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
               "kind" = CASE WHEN "kind" = $1 THEN NULL ELSE "kind" END,
               "guessed_sender" = CASE WHEN "guessed_sender" = $1 THEN NULL ELSE "guessed_sender" END,
               "guessed_kind" = CASE WHEN "guessed_kind" = $1 THEN NULL ELSE "guessed_kind" END,
               "is_stale" = true
           WHERE "person" = $2 AND ("sender" = $1 OR "kind" = $1 OR "guessed_sender" = $1
               OR "guessed_kind" = $1 OR coalesce("guessed_tags", '[]') @> to_jsonb($1::bigint))"#,
    )
    .bind(id)
    .bind(person.clone())
    .execute()?;
    statement(
        r#"DELETE FROM "rule" WHERE "person" = $2 AND $1 IN ("sender", "kind", "tag", "is_kind",
               "has_tag", "names", "takes")"#,
    )
    .bind(id)
    .bind(person.clone())
    .execute()?;
    statement(
        r#"UPDATE "label" SET "parent" = (SELECT l."parent" FROM "label" l WHERE l."id" = $1)
           WHERE "parent" = $1 AND "person" = $2"#,
    )
    .bind(id)
    .bind(person.clone())
    .execute()?;
    statement(r#"DELETE FROM "label" WHERE "id" = $1 AND "person" = $2"#)
        .bind(id)
        .bind(person)
        .execute()?;
    parts::tell(ORDER, "")
}
