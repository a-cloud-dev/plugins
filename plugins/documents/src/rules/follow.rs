use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;

use super::fit::{Met, met};
use super::held;
use crate::history::{By, acting, noting};
use crate::model::Rule;
use crate::order::Guessed;
use crate::own::put_missing;
use crate::shelf::put_tag;

pub fn follow(person: &str, guessed: &mut [Guessed]) -> Result<BTreeSet<i64>> {
    let ids: Vec<i64> = guessed.iter().map(|one| one.id).collect();
    let rules = held(person)?;
    if rules.is_empty() {
        return Ok(BTreeSet::new());
    }
    acting(By::Rule, || {
        noting(person, &ids, || follow_all(rules, &ids, guessed))
    })
}

fn follow_all(rules: Vec<Rule>, ids: &[i64], guessed: &mut [Guessed]) -> Result<BTreeSet<i64>> {
    let mut moved = BTreeSet::new();
    for rule in rules {
        for met in met(&rule, ids)? {
            let Some(one) = guessed.iter_mut().find(|one| one.id == met.id) else {
                continue;
            };
            if met.is_sure {
                if act(&rule, met.id)? {
                    moved.insert(met.id);
                }
            } else {
                propose(&rule, one);
            }
            note(&rule, &met)?;
        }
    }
    Ok(moved)
}

fn propose(rule: &Rule, one: &mut Guessed) {
    let guess = &mut one.guess;
    guess.sender = rule.names.or(guess.sender);
    guess.kind = rule.kind.or(guess.kind);
    guess
        .tags
        .retain(|tag| ![rule.tag, rule.takes].contains(&Some(*tag)));
    guess.tags.extend(rule.tag);
}

fn act(rule: &Rule, document: i64) -> Result<bool> {
    let mut changed = 0;
    if let Some(tag) = rule.tag {
        changed += put_tag(&rule.person, &[document], tag)?;
    }
    if let (Some(field), Some(text)) = (rule.own, &rule.own_text) {
        changed += put_missing(&rule.person, document, field, text)?;
    }
    if let Some(tag) = rule.takes {
        changed += statement(r#"DELETE FROM "tagged" WHERE "document" = $1 AND "label" = $2"#)
            .bind(document)
            .bind(tag)
            .execute()?;
    }
    for (value, text) in [
        (
            rule.kind,
            r#"UPDATE "document" SET "kind" = $2, "settled" = concat("settled", 'k')
               WHERE "id" = $1 AND strpos("settled", 'k') = 0"#,
        ),
        (
            rule.names,
            r#"UPDATE "document" SET "sender" = $2, "settled" = concat("settled", 's')
               WHERE "id" = $1 AND strpos("settled", 's') = 0"#,
        ),
    ] {
        if let Some(value) = value {
            changed += statement(text).bind(document).bind(value).execute()?;
        }
    }
    Ok(changed > 0)
}

fn note(rule: &Rule, met: &Met) -> Result<()> {
    let now = Timestamp::now();
    statement(
        r#"INSERT INTO "followed" ("document", "rule", "at", "is_open") VALUES ($1, $2, $3, $4)
           ON CONFLICT ("document", "rule") DO UPDATE SET "is_open" = excluded."is_open",
               "at" = CASE WHEN $5 THEN excluded."at" ELSE "followed"."at" END"#,
    )
    .bind(met.id)
    .bind(rule.id.get())
    .bind(now)
    .bind(!met.is_sure)
    .bind(met.is_new)
    .execute()?;
    if !met.is_new || !met.is_loud {
        return Ok(());
    }
    statement(
        r#"INSERT INTO "telling" ("rule", "document", "made")
           SELECT $1, $2, $3 WHERE $4 OR EXISTS (SELECT 1 FROM "listener" WHERE "rule" = $1)
           ON CONFLICT ("rule", "document") DO NOTHING"#,
    )
    .bind(rule.id.get())
    .bind(met.id)
    .bind(now)
    .bind(rule.tells_me)
    .execute()
    .map(|_| ())
}

pub fn without_taken(guessed: &mut [Guessed]) -> Result<()> {
    let ids: Vec<i64> = guessed.iter().map(|one| one.id).collect();
    let taken: Vec<(i64, i64)> = statement(
        r#"SELECT f."document", r."takes" FROM "followed" f JOIN "rule" r ON r."id" = f."rule"
           WHERE r."takes" IS NOT NULL
             AND f."document" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(ids))
    .rows()?;
    for one in guessed {
        let is_taken = |tag: &i64| taken.contains(&(one.id, *tag));
        one.guess.tags.retain(|tag| !is_taken(tag));
    }
    Ok(())
}
