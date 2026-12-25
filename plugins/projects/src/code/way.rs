use std::collections::BTreeSet;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::Happened;
use super::read::{NOTHING, SHORT_HASH, flag, text};
use crate::dates;
use crate::tables::{CodeDelivery, NewCodeDelivery};

const HASH_LETTERS: usize = 64;

const WALKED: &str = r#"INSERT INTO "code_step" ("project_id", "repository", "hash", "parent")
  SELECT $1, $2, s ->> 0, s ->> 1 FROM jsonb_array_elements($3) AS s ON CONFLICT DO NOTHING"#;

const SINCE: &str = r#"WITH RECURSIVE "way" ("hash") AS (
    SELECT cast($3 AS text)
    UNION SELECT s."parent" FROM "way" w JOIN "code_step" s
      ON s."project_id" = $1 AND s."repository" = $2 AND s."hash" = w."hash"
    WHERE s."parent" <> '' AND NOT EXISTS (SELECT 1 FROM "code_delivery" d
      WHERE d."project_id" = $1 AND d."place" = $4 AND d."hash" = s."parent"))
  SELECT DISTINCT i."number" FROM (SELECT "hash" FROM "way" LIMIT 5000) w
    JOIN "code_item" c ON c."reference" = w."hash" AND c."kind" = 'commit'
    JOIN "issue" i ON i."id" = c."issue_id"
  WHERE i."project_id" = $1 AND i."archived_at" IS NULL ORDER BY i."number" DESC LIMIT 200"#;

const ENDED: &str = r#"UPDATE "code_item" SET "state" = 'stopped'
  WHERE "kind" = 'deploy' AND "reference" = $2 AND "state" = 'passed'
    AND "issue_id" IN (SELECT i."id" FROM "issue" i WHERE i."project_id" = $1)"#;

fn is_hash(text: &str) -> bool {
    (SHORT_HASH..=HASH_LETTERS).contains(&text.len()) && text != NOTHING
}

pub fn steps(report: &Value) -> Vec<(String, String)> {
    let after = text(report, "/after");
    if !text(report, "/ref").starts_with("refs/heads/") || !is_hash(after) {
        return Vec::new();
    }
    let before = Some(text(report, "/before")).filter(|hash| is_hash(hash));
    let mut parent = before.filter(|_| !flag(report, "/forced")).unwrap_or("");
    let commits = report.pointer("/commits").and_then(Value::as_array);
    let hashes = commits.into_iter().flatten().map(|sent| text(sent, "/id"));
    let mut found = Vec::new();
    for hash in hashes.filter(|hash| is_hash(hash)).chain([after]) {
        if hash != parent {
            found.push((hash.to_owned(), parent.to_owned()));
        }
        parent = hash;
    }
    found
}

pub fn remember(project: i64, repository: &str, steps: &[(String, String)]) -> Result<()> {
    if steps.is_empty() {
        return Ok(());
    }
    acloud::db::statement(WALKED)
        .bind(project)
        .bind(repository.to_owned())
        .bind(Json(json!(steps)))
        .execute()
        .map(drop)
}

fn last(project: i64, place: &str) -> Result<Option<CodeDelivery>> {
    CodeDelivery::query()
        .filter(CodeDelivery::PROJECT_ID.eq(project))
        .filter(CodeDelivery::PLACE.eq(place.to_owned()))
        .order_by_desc("at")
        .first()
}

fn delivered(project: i64, one: &Happened) -> Result<Option<CodeDelivery>> {
    CodeDelivery::query()
        .filter(CodeDelivery::PROJECT_ID.eq(project))
        .filter(CodeDelivery::PLACE.eq(one.reference.clone()))
        .filter(CodeDelivery::HASH.eq(one.commit.clone()))
        .first()
}

pub fn is_replaced(project: i64, one: &Happened) -> Result<bool> {
    if one.kind != "deploy" || one.state != "stopped" {
        return Ok(false);
    }
    let last = last(project, &one.reference)?;
    Ok(last.is_some_and(|last| last.hash != one.commit))
}

pub fn ended(project: i64, one: &Happened) -> Result<bool> {
    let last = last(project, &one.reference)?;
    let is_last = last.is_some_and(|last| last.hash == one.commit);
    if one.kind != "deploy" || one.state != "stopped" || !is_last {
        return Ok(false);
    }
    acloud::db::statement(ENDED)
        .bind(project)
        .bind(one.reference.clone())
        .execute()?;
    Ok(true)
}

pub fn since(project: i64, repository: &str, one: &Happened) -> Result<BTreeSet<i64>> {
    if one.kind != "deploy" || !is_hash(&one.commit) || delivered(project, one)?.is_some() {
        return Ok(BTreeSet::new());
    }
    let numbers: Vec<(i64,)> = acloud::db::statement(SINCE)
        .bind(project)
        .bind(repository.to_owned())
        .bind(one.commit.clone())
        .bind(one.reference.clone())
        .rows()?;
    Ok(numbers.into_iter().map(|(number,)| number).collect())
}

pub fn arrived(project: i64, one: &Happened) -> Result<()> {
    if one.kind != "deploy" || one.state != "passed" || !is_hash(&one.commit) {
        return Ok(());
    }
    let now = dates::now();
    let at = one.at.unwrap_or(now).min(now);
    match delivered(project, one)? {
        Some(mut held) => {
            held.at = held.at.max(at);
            held.update().map(drop)
        }
        None => CodeDelivery::insert(NewCodeDelivery {
            project_id: project,
            place: one.reference.clone(),
            hash: one.commit.clone(),
            at,
        })
        .map(drop),
    }
}
