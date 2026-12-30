use acloud::db::statement;
use acloud::files;
use acloud::prelude::*;

use super::labels::{Group, built_in, label};
use crate::facts::{Facts, typed};
use crate::inbox::Before;
use crate::order::{ALL, ORDER, Rule, add_rule};
use crate::parts;
use crate::source::is_missing;

const LONGEST: usize = 100;
const AT_ONCE: usize = 200;

#[data]
#[derive(Clone, Debug, Default)]
#[serde(default)]
pub struct Fields {
    pub sender: Option<String>,
    pub kind: Option<String>,
    pub date: Option<String>,
    pub amount: Option<String>,
    pub number: Option<String>,
}

#[data]
#[derive(Clone, Debug, Default)]
#[serde(default)]
pub struct NewRule {
    pub sender: String,
    pub words: String,
    pub kind: String,
    pub tag: String,
}

#[derive(Default)]
struct Settled {
    letters: String,
    sender: Option<i64>,
    kind: Option<i64>,
    date: Option<String>,
    amount: Option<i64>,
    currency: Option<String>,
    number: Option<String>,
}

pub fn is_day(text: &str) -> bool {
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

fn settle(person: &str, ids: &[i64], settled: Settled) -> Result<()> {
    statement(
        r#"UPDATE "document" SET
               "sender" = CASE WHEN strpos($3, 's') > 0 THEN $4 ELSE "sender" END,
               "kind" = CASE WHEN strpos($3, 'k') > 0 THEN $5 ELSE "kind" END,
               "date" = CASE WHEN strpos($3, 'd') > 0 THEN $6 ELSE "date" END,
               "amount" = CASE WHEN strpos($3, 'a') > 0 THEN $7 ELSE "amount" END,
               "currency" = CASE WHEN strpos($3, 'a') > 0 THEN coalesce($8, "currency",
                   (SELECT w."facts"->>'currency' FROM "paper" w WHERE w."id" = "document"."paper"))
                   ELSE "currency" END,
               "number" = CASE WHEN strpos($3, 'n') > 0 THEN $9 ELSE "number" END,
               "settled" = (SELECT coalesce(string_agg(e.letter, ''), '')
                   FROM jsonb_array_elements_text('["d", "s", "k", "a", "n", "t"]'::jsonb) AS e(letter)
                   WHERE strpos("document"."settled", e.letter) > 0 OR strpos($3, e.letter) > 0),
               "taught" = $10, "before" = NULL
           WHERE "person" = $1
             AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .bind(settled.letters)
    .bind(settled.sender)
    .bind(settled.kind)
    .bind(settled.date)
    .bind(settled.amount)
    .bind(settled.currency)
    .bind(settled.number)
    .bind(Timestamp::now())
    .execute()
    .map(|_| ())
}

fn written(text: &str) -> Result<Option<String>> {
    let text = text.trim();
    if text.chars().count() > LONGEST {
        return Err(Error::invalid("this is too long"));
    }
    Ok(Some(text.to_owned()).filter(|text| !text.is_empty()))
}

impl Fields {
    pub fn is_clearing(&self) -> bool {
        let given = [
            &self.sender,
            &self.kind,
            &self.date,
            &self.amount,
            &self.number,
        ];
        given
            .into_iter()
            .flatten()
            .any(|text| text.trim().is_empty())
    }
}

pub fn set_fields(ids: &[i64], fields: &Fields) -> Result<()> {
    let person = me()?.id;
    let mut settled = Settled::default();
    if let Some(name) = &fields.sender {
        settled.letters.push('s');
        settled.sender = label(&person, Group::Sender, name)?;
    }
    if let Some(name) = &fields.kind {
        settled.letters.push('k');
        settled.kind = label(&person, Group::Kind, name)?;
    }
    if let Some(date) = &fields.date {
        settled.letters.push('d');
        settled.date = written(date)?;
        if settled.date.as_deref().is_some_and(|date| !is_day(date)) {
            return Err(Error::invalid("this is no date"));
        }
    }
    if let Some(amount) = &fields.amount {
        settled.letters.push('a');
        if let Some(amount) = written(amount)? {
            let (cents, currency) =
                typed(&amount).ok_or_else(|| Error::invalid("this is no amount"))?;
            settled.amount = Some(cents);
            settled.currency = currency.map(str::to_owned);
        }
    }
    if let Some(number) = &fields.number {
        settled.letters.push('n');
        settled.number = written(number)?;
    }
    settle(&person, ids, settled)?;
    parts::tell(ORDER, "")
}

type Waiting = (
    i64,
    String,
    String,
    Option<Json<Facts>>,
    Option<i64>,
    Option<i64>,
    Option<Json<Vec<i64>>>,
);

pub fn confirm(ids: &[i64]) -> Result<()> {
    if ids.len() > AT_ONCE {
        return Err(Error::invalid("these are too many at once"));
    }
    let person = me()?.id;
    let rows: Vec<Waiting> = statement(
        r#"SELECT d."id", d."settled", w."file", w."facts", d."guessed_sender", d."guessed_kind",
                  d."guessed_tags"
           FROM "document" d JOIN "place" p ON p."id" = d."place"
           JOIN "paper" w ON w."id" = d."paper"
           WHERE d."person" = $1 AND p."person" = $1 AND w."state" = 'done'
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.clone())
    .bind(Json(ids.to_vec()))
    .rows()?;
    for row in rows {
        match files::get(&row.2) {
            Ok(_) => confirm_one(&person, row)?,
            Err(error) if is_missing(&error) => {}
            Err(error) => return Err(error),
        }
    }
    parts::tell(ORDER, "")
}

fn confirm_one(person: &str, row: Waiting) -> Result<()> {
    let (id, before, _, facts, sender, kind, tags) = row;
    let facts = facts.map(|facts| facts.0).unwrap_or_default();
    let is_open = |letter: char| !before.contains(letter);
    let sender = match (sender, &facts.sender) {
        (None, Some(name)) if is_open('s') => label(person, Group::Sender, name)?,
        (sender, _) => sender,
    };
    let kind = match (kind, facts.kind) {
        (None, Some(class)) if is_open('k') => Some(built_in(person, class)?),
        (kind, _) => kind,
    };
    let tags = tags.map(|tags| tags.0).filter(|_| is_open('t'));
    let held = Before {
        tags: put_tags(person, id, &tags.unwrap_or_default())?,
        settled: before.clone(),
    };
    let settled = Settled {
        letters: ALL.chars().filter(|letter| is_open(*letter)).collect(),
        sender,
        kind,
        date: facts.date,
        amount: facts.amount,
        currency: facts.currency,
        number: facts.number,
    };
    settle(person, &[id], settled)?;
    statement(r#"UPDATE "document" SET "before" = $2 WHERE "id" = $1 AND length($3) < 6"#)
        .bind(id)
        .bind(Json(held))
        .bind(before)
        .execute()
        .map(|_| ())
}

fn put_tags(person: &str, document: i64, tags: &[i64]) -> Result<Vec<i64>> {
    let mut put = Vec::new();
    for tag in tags {
        if put_tag(person, &[document], *tag)? > 0 {
            put.push(*tag);
        }
    }
    Ok(put)
}

pub fn put_tag(person: &str, ids: &[i64], tag: i64) -> Result<u64> {
    statement(
        r#"INSERT INTO "tagged" ("document", "label")
           SELECT d."id", l."id" FROM "document" d JOIN "label" l ON l."person" = d."person"
           WHERE d."person" = $1 AND l."id" = $3 AND l."sort" = 'tag'
             AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)
           ON CONFLICT ("document", "label") DO NOTHING"#,
    )
    .bind(person.to_owned())
    .bind(Json(ids.to_vec()))
    .bind(tag)
    .execute()
}

pub fn tag(ids: &[i64], name: &str, is_on: bool) -> Result<()> {
    let person = me()?.id;
    let Some(label) = label(&person, Group::Tag, name)? else {
        return Err(Error::invalid("a tag needs a name"));
    };
    let mut settled = Settled::default();
    if is_on {
        put_tag(&person, ids, label)?;
    } else {
        settled.letters.push('t');
        statement(
            r#"DELETE FROM "tagged" WHERE "label" = $3 AND "document" IN (
                   SELECT d."id" FROM "document" d WHERE d."person" = $1
                     AND d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e))"#,
        )
        .bind(person.clone())
        .bind(Json(ids.to_vec()))
        .bind(label)
        .execute()?;
    }
    settle(&person, ids, settled)?;
    parts::tell(ORDER, "")
}

pub fn keep_rule(rule: &NewRule) -> Result<()> {
    let person = me()?.id;
    let rule = Rule {
        id: 0,
        sender: label(&person, Group::Sender, &rule.sender)?,
        words: rule.words.clone(),
        kind: label(&person, Group::Kind, &rule.kind)?,
        tag: label(&person, Group::Tag, &rule.tag)?,
    };
    add_rule(&person, rule)
}
