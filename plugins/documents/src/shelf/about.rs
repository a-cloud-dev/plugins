use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::facts::{Class, Facts};
use crate::order::ALL;
use crate::pieces::by_many;

#[data]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct About {
    pub amount: Option<i64>,
    pub currency: Option<String>,
    pub number: Option<String>,
    pub named: Option<String>,
    pub class: Option<Class>,
    pub maybe: Vec<i64>,
    pub proposed: Vec<Field>,
    pub doubted: Vec<Field>,
    pub checked: bool,
    pub dated: bool,
}

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Field {
    Date,
    Sender,
    Kind,
    Amount,
    Number,
    Tags,
}

type Row = (
    i64,
    String,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i64>,
    Option<Json<Vec<i64>>>,
    Option<Json<Facts>>,
    bool,
);

pub fn about(ids: &[i64]) -> Result<BTreeMap<i64, About>> {
    let rows: Vec<Row> = by_many(ids, |ids| {
        statement(
            r#"SELECT d."id", d."settled", d."amount", d."currency", d."number", d."guessed_sender",
                  d."guessed_kind", d."guessed_tags", w."facts",
                  CASE WHEN strpos(d."settled", 'd') > 0 THEN d."date" ELSE w."day" END IS NOT NULL
           FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           WHERE d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
        )
        .bind(Json(ids))
        .rows()
    })?;
    Ok(rows.into_iter().map(one).collect())
}

fn one(row: Row) -> (i64, About) {
    let (id, settled, amount, currency, number, sender, kind, tags, facts, dated) = row;
    let facts = facts.map(|facts| facts.0).unwrap_or_default();
    let is_open = |letter: char| !settled.contains(letter);
    let maybe = tags.map(|tags| tags.0).filter(|_| is_open('t'));
    let maybe = maybe.unwrap_or_default();
    let doubted = [
        (Field::Date, "date"),
        (Field::Amount, "amount"),
        (Field::Number, "number"),
    ];
    let has_doubt = |name: &str| facts.doubted.iter().any(|one| one == name);
    let proposed: Vec<Field> = [
        (Field::Date, 'd', facts.date.is_some()),
        (
            Field::Sender,
            's',
            sender.is_some() || facts.sender.is_some(),
        ),
        (Field::Kind, 'k', kind.is_some() || facts.kind.is_some()),
        (Field::Amount, 'a', facts.amount.is_some()),
        (Field::Number, 'n', facts.number.is_some()),
        (Field::Tags, 't', !maybe.is_empty()),
    ]
    .into_iter()
    .filter(|(_, letter, is_there)| *is_there && is_open(*letter))
    .map(|(field, ..)| field)
    .collect();
    let doubted = doubted
        .into_iter()
        .filter(|(field, name)| proposed.contains(field) && has_doubt(name))
        .map(|(field, _)| field)
        .collect();
    let about = About {
        amount: if is_open('a') { facts.amount } else { amount },
        currency: if is_open('a') {
            facts.currency
        } else {
            currency
        },
        number: if is_open('n') { facts.number } else { number },
        named: facts.sender.filter(|_| sender.is_none() && is_open('s')),
        class: facts.kind.filter(|_| kind.is_none() && is_open('k')),
        maybe,
        proposed,
        doubted,
        checked: settled.len() == ALL.len(),
        dated,
    };
    (id, about)
}
