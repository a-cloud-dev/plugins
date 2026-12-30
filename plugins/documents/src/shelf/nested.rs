use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;

use super::labels::{Group, label};

const DEEPEST: usize = 5;
const COLOURS: [&str; 10] = [
    "blue", "teal", "green", "amber", "orange", "red", "pink", "violet", "indigo", "gray",
];

#[data]
#[derive(Clone, Debug, Default)]
#[serde(default)]
pub struct Shape {
    pub name: String,
    pub parent: Option<i64>,
    pub colour: Option<String>,
    pub is_inbox: bool,
}

type Pairs = Vec<(i64, Option<i64>)>;

fn pairs(person: &str) -> Result<Pairs> {
    statement(r#"SELECT "id", "parent" FROM "label" WHERE "person" = $1 AND "sort" = 'tag'"#)
        .bind(person.to_owned())
        .rows()
}

fn inner(pairs: &Pairs, tag: i64) -> (BTreeSet<i64>, usize) {
    let mut all = BTreeSet::from([tag]);
    let mut level = all.clone();
    let mut deep = 0;
    loop {
        let is_below = |parent: &Option<i64>| parent.is_some_and(|parent| level.contains(&parent));
        let next = pairs.iter().filter(|(_, parent)| is_below(parent));
        let next: BTreeSet<i64> = next
            .map(|(id, _)| *id)
            .filter(|id| !all.contains(id))
            .collect();
        if next.is_empty() {
            return (all, deep);
        }
        deep += 1;
        all.extend(&next);
        level = next;
    }
}

pub fn with_inner(person: &str, tag: Option<i64>) -> Result<Option<Json<Vec<i64>>>> {
    let Some(tag) = tag else {
        return Ok(None);
    };
    let (all, _) = inner(&pairs(person)?, tag);
    Ok(Some(Json(all.into_iter().collect())))
}

fn above(pairs: &Pairs, parent: Option<i64>) -> usize {
    let mut many = 0;
    let mut next = parent;
    while let Some(tag) = next.filter(|_| many <= DEEPEST) {
        many += 1;
        let found = pairs.iter().find(|(id, _)| *id == tag);
        next = found.and_then(|(_, parent)| *parent);
    }
    many
}

pub fn make_tag(shape: &Shape) -> Result<()> {
    let person = me()?.id;
    let tag = label(&person, Group::Tag, &shape.name)?
        .ok_or_else(|| Error::invalid("a tag needs a name"))?;
    shape_tag(tag, shape)
}

pub fn shape_tag(tag: i64, shape: &Shape) -> Result<()> {
    let person = me()?.id;
    let pairs = pairs(&person)?;
    let is_own = |tag: i64| pairs.iter().any(|(id, _)| *id == tag);
    if !is_own(tag) || shape.parent.is_some_and(|parent| !is_own(parent)) {
        return Err(Error::not_found());
    }
    let (below, deep) = inner(&pairs, tag);
    if shape.parent.is_some_and(|parent| below.contains(&parent)) {
        return Err(Error::invalid("a tag cannot be in itself"));
    }
    if above(&pairs, shape.parent) + deep >= DEEPEST {
        return Err(Error::invalid("tags go five deep"));
    }
    let colour = shape.colour.clone().filter(|colour| !colour.is_empty());
    if colour
        .as_deref()
        .is_some_and(|colour| !COLOURS.contains(&colour))
    {
        return Err(Error::invalid("this colour is not there"));
    }
    if shape.is_inbox {
        statement(r#"UPDATE "label" SET "is_inbox" = false WHERE "person" = $1 AND "is_inbox""#)
            .bind(person.clone())
            .execute()?;
    }
    statement(
        r#"UPDATE "label" SET "parent" = $3, "colour" = $4, "is_inbox" = $5
           WHERE "id" = $1 AND "person" = $2"#,
    )
    .bind(tag)
    .bind(person.clone())
    .bind(shape.parent)
    .bind(colour)
    .bind(shape.is_inbox)
    .execute()?;
    statement(
        r#"UPDATE "document" SET "is_stale" = true WHERE "person" = $1
           AND EXISTS (SELECT 1 FROM "rule" WHERE "person" = $1 AND "has_tag" IS NOT NULL)"#,
    )
    .bind(person)
    .execute()?;
    crate::parts::tell(crate::order::ORDER, "")
}
