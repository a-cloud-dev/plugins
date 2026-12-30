use acloud::db::statement;
use acloud::prelude::*;

use crate::folded::folded;

const LONGEST: usize = 60;
const MOST: i64 = 30;
const MOST_CHOICES: usize = 50;

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Sort {
    #[default]
    Text,
    Number,
    Money,
    Day,
    Truth,
    Choice,
    Link,
}

const SORTS: [(Sort, &str); 7] = [
    (Sort::Text, "text"),
    (Sort::Number, "number"),
    (Sort::Money, "money"),
    (Sort::Day, "day"),
    (Sort::Truth, "truth"),
    (Sort::Choice, "choice"),
    (Sort::Link, "link"),
];

impl Sort {
    fn name(self) -> &'static str {
        let found = SORTS.iter().find(|(sort, _)| *sort == self);
        found.map_or("text", |(_, name)| name)
    }

    fn named(name: &str) -> Self {
        let found = SORTS.iter().find(|(_, known)| *known == name);
        found.map_or(Self::Text, |(sort, _)| *sort)
    }
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub id: i64,
    pub name: String,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OwnField {
    pub id: i64,
    pub name: String,
    pub sort: Sort,
    pub choices: Vec<Choice>,
    pub is_column: bool,
}

#[data]
#[derive(Clone, Debug, Default)]
#[serde(default)]
pub struct NewField {
    pub name: String,
    pub sort: Sort,
    pub choices: Vec<Choice>,
    pub is_column: bool,
}

type Row = (i64, String, String, Json<Vec<Choice>>, bool);

pub fn fields(person: &str) -> Result<Vec<OwnField>> {
    let rows: Vec<Row> = statement(
        r#"SELECT "id", "name", "sort", "choices", "is_column" FROM "slot"
           WHERE "person" = $1 ORDER BY "folded""#,
    )
    .bind(person.to_owned())
    .rows()?;
    let fields = rows
        .into_iter()
        .map(|(id, name, sort, choices, is_column)| OwnField {
            id,
            name,
            sort: Sort::named(&sort),
            choices: choices.0,
            is_column,
        });
    Ok(fields.collect())
}

pub fn one(person: &str, id: i64) -> Result<OwnField> {
    let found = fields(person)?.into_iter().find(|field| field.id == id);
    found.ok_or_else(Error::not_found)
}

fn choices(new: &NewField, old: &[Choice]) -> Result<Vec<Choice>> {
    if new.sort != Sort::Choice {
        return Ok(Vec::new());
    }
    let mut last = old.iter().map(|choice| choice.id).max().unwrap_or_default();
    let mut kept: Vec<Choice> = Vec::new();
    for choice in &new.choices {
        let name = choice.name.trim();
        if name.is_empty() {
            continue;
        }
        if name.chars().count() > LONGEST {
            return Err(Error::invalid("this name is too long"));
        }
        if kept.iter().any(|one| folded(&one.name) == folded(name)) {
            return Err(Error::invalid("this choice is there twice"));
        }
        let is_known = old.iter().any(|one| one.id == choice.id)
            && !kept.iter().any(|one| one.id == choice.id);
        if !is_known {
            last += 1;
        }
        kept.push(Choice {
            id: if is_known { choice.id } else { last },
            name: name.to_owned(),
        });
    }
    if kept.is_empty() || kept.len() > MOST_CHOICES {
        return Err(Error::invalid("a choice has 1 to 50 words"));
    }
    Ok(kept)
}

pub fn keep_field(id: Option<i64>, new: &NewField) -> Result<()> {
    let person = me()?.id;
    let name = new.name.trim();
    if name.is_empty() || name.chars().count() > LONGEST {
        return Err(Error::invalid("a name has 1 to 60 letters"));
    }
    let all = fields(&person)?;
    let is_taken = |field: &&OwnField| Some(field.id) != id && folded(&field.name) == folded(name);
    if all.iter().any(|field| is_taken(&field)) {
        return Err(Error::invalid("this name is there already"));
    }
    let Some(id) = id else {
        return make(&person, name, new);
    };
    let old = all.iter().find(|field| field.id == id);
    let old = old.ok_or_else(Error::not_found)?;
    if old.sort != new.sort {
        return Err(Error::invalid("the sort of a field stays"));
    }
    let choices = choices(new, &old.choices)?;
    for gone in &old.choices {
        if !choices.iter().any(|choice| choice.id == gone.id) {
            drop_choice(id, gone.id)?;
        }
    }
    statement(
        r#"UPDATE "slot" SET "name" = $3, "folded" = $4, "choices" = $5, "is_column" = $6
           WHERE "id" = $1 AND "person" = $2"#,
    )
    .bind(id)
    .bind(person)
    .bind(name.to_owned())
    .bind(folded(name))
    .bind(Json(choices))
    .bind(new.is_column && new.sort != Sort::Link)
    .execute()
    .map(|_| ())
}

fn make(person: &str, name: &str, new: &NewField) -> Result<()> {
    let made = statement(
        r#"INSERT INTO "slot" ("person", "name", "folded", "sort", "choices", "is_column")
           SELECT $1, $2, $3, $4, $5, $6
           WHERE (SELECT count(*) FROM "slot" WHERE "person" = $1) < $7 RETURNING "id""#,
    )
    .bind(person.to_owned())
    .bind(name.to_owned())
    .bind(folded(name))
    .bind(new.sort.name().to_owned())
    .bind(Json(choices(new, &[])?))
    .bind(new.is_column && new.sort != Sort::Link)
    .bind(MOST)
    .one::<(i64,)>()?;
    made.map(|_| ())
        .ok_or_else(|| Error::invalid("there are 30 fields already"))
}

fn drop_choice(field: i64, choice: i64) -> Result<()> {
    for text in [
        r#"DELETE FROM "value" WHERE "field" = $1 AND "text" = $2"#,
        r#"DELETE FROM "rule" WHERE ("own" = $1 AND "own_text" = $2)
               OR ("if_field" = $1 AND "if_holds" = $2)"#,
    ] {
        statement(text)
            .bind(field)
            .bind(choice.to_string())
            .execute()?;
    }
    Ok(())
}

pub fn drop_field(id: i64) -> Result<()> {
    let person = me()?.id;
    one(&person, id)?;
    for text in [
        r#"DELETE FROM "rule" WHERE "person" = $2 AND $1 IN ("own", "if_field", "day_field")"#,
        r#"DELETE FROM "slot" WHERE "person" = $2 AND "id" = $1"#,
    ] {
        statement(text).bind(id).bind(person.clone()).execute()?;
    }
    Ok(())
}
