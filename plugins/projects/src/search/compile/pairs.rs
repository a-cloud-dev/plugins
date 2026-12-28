use std::collections::BTreeMap;

use acloud::prelude::*;

use super::scope::Scope;
use crate::transfer::stages::{has_pair, is_same, plain_name};

const HELD: &str = r#"SELECT "project_id", "id", "name" FROM "status"
  WHERE "project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))"#;

pub struct Paired {
    pub project: i64,
    pub id: i64,
    pub name: String,
}

fn of_project<'a>(held: &'a [Paired], word: &str) -> Vec<&'a Paired> {
    if held.iter().any(|status| status.name.to_lowercase() == word) {
        return Vec::new();
    }
    let plain = plain_name(word);
    let spelled: Vec<_> = held
        .iter()
        .filter(|status| plain_name(&status.name) == plain)
        .collect();
    if !spelled.is_empty() {
        return spelled;
    }
    held.iter()
        .filter(|status| is_same(&status.name, word))
        .collect()
}

pub fn found(scope: &Scope, words: &[String]) -> Result<Vec<Paired>> {
    let words: Vec<&String> = words.iter().filter(|word| has_pair(word)).collect();
    if words.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<(i64, i64, String)> =
        acloud::db::statement(HELD).bind(scope.projects()).rows()?;
    let mut projects: BTreeMap<i64, Vec<Paired>> = BTreeMap::new();
    for (project, id, name) in rows {
        let status = Paired { project, id, name };
        projects.entry(project).or_default().push(status);
    }
    let paired = projects.values().flat_map(|held| {
        let of_word = |word: &&String| of_project(held, word);
        words.iter().flat_map(of_word)
    });
    Ok(paired
        .map(|status| Paired {
            project: status.project,
            id: status.id,
            name: status.name.to_lowercase(),
        })
        .collect())
}
