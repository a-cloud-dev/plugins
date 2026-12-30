use acloud::db::statement;
use acloud::prelude::*;

use super::{Only, ResultsInput};
use crate::sending;
use crate::tables::{Answer, Form};

const AT_ONCE: i64 = 50;
const CHUNK: i64 = 200;

macro_rules! fitting {
    ($before:literal, $after:literal) => {
        concat!(
            $before,
            r#" FROM "answer" WHERE "form" = $1 AND ($2 = '' OR $3 = ''
                OR "given" -> $2 -> 'picks' ? $3
                OR "given" -> $2 ->> 'number' = $3
                OR ($3 = 'other' AND "given" -> $2 -> 'other' IS NOT NULL)) "#,
            $after
        )
    };
}

pub(super) use fitting;

pub struct Picked {
    pub total: i64,
    pub answers: Vec<Answer>,
}

pub fn count(form: Id, only: &Only) -> Result<i64> {
    if only.item.is_empty() || only.is.is_empty() {
        return sending::count(form);
    }
    let found = statement(fitting!("SELECT count(*)", ""))
        .bind(form)
        .bind(only.item.clone())
        .bind(only.is.clone())
        .one::<(i64,)>()?;
    Ok(found.map_or(0, |(count,)| count))
}

pub fn size(form: Id, only: &Only) -> Result<(i64, i64)> {
    let found = statement(fitting!(
        r#"SELECT count(*), coalesce(sum(octet_length("given"::text)), 0)::bigint"#,
        ""
    ))
    .bind(form)
    .bind(only.item.clone())
    .bind(only.is.clone())
    .one()?;
    Ok(found.unwrap_or_default())
}

fn whole(form: &Form, ids: Vec<(Id,)>) -> Result<Vec<Answer>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Id> = ids.into_iter().map(|(id,)| id).collect();
    let order = if form.rules.names { "id" } else { "code" };
    Answer::query()
        .filter(Answer::ID.is_in(ids))
        .order_by_desc(order)
        .all()
}

pub fn shown(form: &Form, input: &ResultsInput) -> Result<Picked> {
    let ids = statement(fitting!(
        r#"SELECT "id""#,
        r#"ORDER BY CASE WHEN $4 THEN "id" END DESC, "code" DESC LIMIT $5 OFFSET $6"#
    ))
    .bind(form.id)
    .bind(input.only.item.clone())
    .bind(input.only.is.clone())
    .bind(form.rules.names)
    .bind(AT_ONCE)
    .bind(i64::from(input.from))
    .rows()?;
    Ok(Picked {
        total: count(form.id, &input.only)?,
        answers: whole(form, ids)?,
    })
}

fn after(form: &Form, only: &Only, last: Option<&Answer>) -> Result<Vec<Answer>> {
    let ids = statement(fitting!(
        r#"SELECT "id""#,
        r#"AND ($5::bigint IS NULL OR CASE WHEN $4 THEN "id" < $5 ELSE "code" < $6 END)
           ORDER BY CASE WHEN $4 THEN "id" END DESC, "code" DESC LIMIT $7"#
    ))
    .bind(form.id)
    .bind(only.item.clone())
    .bind(only.is.clone())
    .bind(form.rules.names)
    .bind(last.map(|answer| answer.id))
    .bind(last.map(|answer| answer.code.clone()))
    .bind(CHUNK)
    .rows()?;
    whole(form, ids)
}

pub fn each(form: &Form, only: &Only, mut see: impl FnMut(&[Answer]) -> Result<()>) -> Result<()> {
    let mut last: Option<Answer> = None;
    loop {
        let mut answers = after(form, only, last.as_ref())?;
        see(&answers)?;
        let is_end = i64::try_from(answers.len()).unwrap_or(i64::MAX) < CHUNK;
        last = answers.pop();
        if is_end {
            return Ok(());
        }
    }
}
