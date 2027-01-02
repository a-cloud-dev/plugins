mod days;
mod fit;
mod follow;
mod keep;
mod tell;

use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::model::Rule;

pub use days::wake;
pub use follow::{follow, without_taken};
pub use keep::{NewWorkflow, drop_rule, find_people, keep};
pub use tell::{Thing, is_waiting, short, tell_some, things_of};

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Moment {
    #[default]
    Fits,
    Changed,
    Day,
}

impl Moment {
    fn name(self) -> &'static str {
        match self {
            Self::Fits => "fits",
            Self::Changed => "changed",
            Self::Day => "day",
        }
    }

    fn named(name: &str) -> Self {
        let all = [Self::Changed, Self::Day];
        let found = all.into_iter().find(|one| one.name() == name);
        found.unwrap_or_default()
    }
}

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Base {
    #[default]
    Date,
    Added,
    Own,
}

impl Base {
    fn name(self) -> &'static str {
        match self {
            Self::Date => "date",
            Self::Added => "added",
            Self::Own => "own",
        }
    }

    fn named(name: &str) -> Self {
        let all = [Self::Added, Self::Own];
        let found = all.into_iter().find(|one| one.name() == name);
        found.unwrap_or_default()
    }
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Somebody {
    pub id: String,
    pub name: String,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Workflow {
    pub id: i64,
    pub moment: Moment,
    pub base: Base,
    pub days: i64,
    pub sender: Option<i64>,
    pub words: String,
    pub is_kind: Option<i64>,
    pub has_tag: Option<i64>,
    pub place: Option<i64>,
    pub names: Option<i64>,
    pub kind: Option<i64>,
    pub tag: Option<i64>,
    pub takes: Option<i64>,
    pub tells_me: bool,
    pub people: Vec<Somebody>,
    pub note: String,
    pub if_field: Option<i64>,
    pub if_holds: Option<String>,
    pub if_least: Option<String>,
    pub if_most: Option<String>,
    pub own: Option<i64>,
    pub own_text: Option<String>,
    pub day_field: Option<i64>,
}

fn held(person: &str) -> Result<Vec<Rule>> {
    Rule::query()
        .filter(Rule::PERSON.eq(person.to_owned()))
        .order_by("id")
        .all()
}

pub fn rules(person: &str) -> Result<Vec<Workflow>> {
    let held = held(person)?;
    if held.is_empty() {
        return Ok(Vec::new());
    }
    let mut people = told(person)?;
    let rules = held.into_iter().map(|rule| Workflow {
        id: rule.id.get(),
        moment: Moment::named(&rule.moment),
        base: Base::named(&rule.base),
        days: rule.days,
        sender: rule.sender,
        words: rule.words,
        is_kind: rule.is_kind,
        has_tag: rule.has_tag,
        place: rule.place,
        names: rule.names,
        kind: rule.kind,
        tag: rule.tag,
        takes: rule.takes,
        tells_me: rule.tells_me,
        people: people.remove(&rule.id.get()).unwrap_or_default(),
        note: rule.note,
        if_field: rule.if_field,
        if_holds: rule.if_holds,
        if_least: rule.if_least,
        if_most: rule.if_most,
        own: rule.own,
        own_text: rule.own_text,
        day_field: rule.day_field,
    });
    Ok(rules.collect())
}

fn told(person: &str) -> Result<BTreeMap<i64, Vec<Somebody>>> {
    let rows: Vec<(i64, String)> = statement(
        r#"SELECT l."rule", l."person" FROM "listener" l JOIN "rule" r ON r."id" = l."rule"
           WHERE r."person" = $1 ORDER BY l."id""#,
    )
    .bind(person.to_owned())
    .rows()?;
    let mut told: BTreeMap<i64, Vec<Somebody>> = BTreeMap::new();
    if rows.is_empty() {
        return Ok(told);
    }
    let mut ids: Vec<String> = rows.iter().map(|(_, id)| id.clone()).collect();
    ids.sort();
    ids.dedup();
    let names: BTreeMap<String, String> = acloud::people(&ids)?
        .into_iter()
        .map(|one| (one.id, one.name))
        .collect();
    for (rule, id) in rows {
        if let Some(name) = names.get(&id).cloned() {
            told.entry(rule).or_default().push(Somebody { id, name });
        }
    }
    Ok(told)
}
