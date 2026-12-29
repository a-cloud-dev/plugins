use acloud::db::statement;
use acloud::prelude::*;

use super::ORDER;
use super::guess::Guessed;
use crate::parts;
use crate::words::Words;

const MOST: i64 = 50;
const LONGEST: usize = 200;

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rule {
    pub id: i64,
    pub sender: Option<i64>,
    pub words: String,
    pub kind: Option<i64>,
    pub tag: Option<i64>,
}

type Row = (i64, Option<i64>, String, Option<i64>, Option<i64>);

pub fn rules(person: &str) -> Result<Vec<Rule>> {
    let rows: Vec<Row> = statement(
        r#"SELECT "id", "sender", "words", "kind", "tag" FROM "rule"
           WHERE "person" = $1 ORDER BY "id""#,
    )
    .bind(person.to_owned())
    .rows()?;
    let rules = rows.into_iter().map(|(id, sender, words, kind, tag)| Rule {
        id,
        sender,
        words,
        kind,
        tag,
    });
    Ok(rules.collect())
}

pub fn add_rule(person: &str, rule: Rule) -> Result<()> {
    let words = rule.words.trim().to_owned();
    let is_empty = rule.sender.is_none() && Words::of(&words).wanted.is_empty();
    if is_empty || (rule.kind.is_none() && rule.tag.is_none()) {
        return Err(Error::invalid("a rule needs a condition and a result"));
    }
    if words.chars().count() > LONGEST {
        return Err(Error::invalid("these are too many words"));
    }
    let made = statement(
        r#"INSERT INTO "rule" ("person", "sender", "words", "kind", "tag")
           SELECT $1, $2, $3, $4, $5
           WHERE (SELECT count(*) FROM "rule" WHERE "person" = $1) < $6 RETURNING "id""#,
    )
    .bind(person.to_owned())
    .bind(rule.sender)
    .bind(words)
    .bind(rule.kind)
    .bind(rule.tag)
    .bind(MOST)
    .one::<(i64,)>()?;
    if made.is_none() {
        return Err(Error::invalid("there are too many rules already"));
    }
    statement(r#"UPDATE "document" SET "is_stale" = true WHERE "person" = $1"#)
        .bind(person.to_owned())
        .execute()?;
    parts::tell(ORDER, "")
}

pub fn drop_rule(person: &str, id: i64) -> Result<()> {
    statement(r#"DELETE FROM "rule" WHERE "id" = $1 AND "person" = $2"#)
        .bind(id)
        .bind(person.to_owned())
        .execute()
        .map(|_| ())
}

fn said(ids: &[i64], words: &Words) -> Result<Vec<i64>> {
    let rows: Vec<(i64,)> = statement(
        r#"SELECT d."id" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           WHERE d."id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)
             AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($2) AS a(word)
                 WHERE strpos(w."folded", a.word) = 0 AND NOT EXISTS (SELECT 1 FROM "sheet" s
                     WHERE s."paper" = w."id" AND strpos(s."folded", a.word) > 0))
             AND NOT EXISTS (SELECT 1 FROM jsonb_array_elements_text($3) AS b(word)
                 WHERE strpos(w."folded", b.word) > 0 OR EXISTS (SELECT 1 FROM "sheet" s
                     WHERE s."paper" = w."id" AND strpos(s."folded", b.word) > 0))"#,
    )
    .bind(Json(ids.to_vec()))
    .bind(Json(words.wanted.clone()))
    .bind(Json(words.unwanted.clone()))
    .rows()?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

pub fn apply(person: &str, guessed: &mut [Guessed]) -> Result<()> {
    for rule in rules(person)? {
        let words = Words::of(&rule.words);
        let is_from = |one: &Guessed| {
            let is_settled = one.settled.contains('s');
            let sender = if is_settled {
                one.sender
            } else {
                one.guess.sender
            };
            rule.sender.is_none_or(|wanted| sender == Some(wanted))
        };
        let asked: Vec<i64> = guessed
            .iter()
            .filter(|one| !one.ruled.contains(&rule.id) && is_from(one))
            .map(|one| one.id)
            .collect();
        if asked.is_empty() {
            continue;
        }
        let met = said(&asked, &words)?;
        for one in guessed.iter_mut().filter(|one| met.contains(&one.id)) {
            if rule.sender.is_none() || one.settled.contains('s') {
                follow(&rule, one)?;
                one.ruled.push(rule.id);
            } else {
                one.guess.kind = rule.kind.or(one.guess.kind);
                one.guess.tags.retain(|tag| Some(*tag) != rule.tag);
                one.guess.tags.extend(rule.tag);
            }
        }
    }
    Ok(())
}

fn follow(rule: &Rule, one: &Guessed) -> Result<()> {
    if let Some(tag) = rule.tag {
        statement(
            r#"INSERT INTO "tagged" ("document", "label") VALUES ($1, $2)
               ON CONFLICT ("document", "label") DO NOTHING"#,
        )
        .bind(one.id)
        .bind(tag)
        .execute()?;
    }
    if rule.kind.is_none() || one.settled.contains('k') {
        return Ok(());
    }
    statement(
        r#"UPDATE "document" SET "kind" = $2, "settled" = concat("settled", 'k')
           WHERE "id" = $1"#,
    )
    .bind(one.id)
    .bind(rule.kind)
    .execute()
    .map(|_| ())
}
