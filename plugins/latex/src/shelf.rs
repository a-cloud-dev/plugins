use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;

use crate::language::refuse;

const MOST_TAGS: usize = 20;
const MOST_TAG: usize = 40;

pub fn star(project: Id, starred: bool) -> Result<()> {
    statement(
        "INSERT INTO shelf (person, project, starred) VALUES ($1, $2, $3)
         ON CONFLICT (person, project) DO UPDATE SET starred = $3",
    )
    .bind(me()?.id)
    .bind(project)
    .bind(starred)
    .execute()?;
    Ok(())
}

pub fn archive(project: Id, archived: bool) -> Result<()> {
    statement(
        "INSERT INTO shelf (person, project, starred, archived) VALUES ($1, $2, false, $3)
         ON CONFLICT (person, project) DO UPDATE SET archived = $3",
    )
    .bind(me()?.id)
    .bind(project)
    .bind(archived)
    .execute()?;
    Ok(())
}

fn cleaned(tags: &[String]) -> Result<Vec<String>> {
    let mut seen = BTreeSet::new();
    let words = tags.iter().map(|tag| {
        let words: Vec<&str> = tag.split_whitespace().collect();
        words.join(" ").chars().take(MOST_TAG).collect::<String>()
    });
    let tags: Vec<String> = words
        .filter(|tag| !tag.is_empty() && seen.insert(tag.to_lowercase()))
        .collect();
    if tags.len() > MOST_TAGS {
        return Err(refuse(
            "A project takes up to 20 tags",
            "Ein Projekt nimmt bis zu 20 Schlagwörter",
        ));
    }
    Ok(tags)
}

pub fn tag(project: Id, tags: &[String]) -> Result<()> {
    statement(
        "INSERT INTO shelf (person, project, starred, tags) VALUES ($1, $2, false, $3)
         ON CONFLICT (person, project) DO UPDATE SET tags = $3",
    )
    .bind(me()?.id)
    .bind(project)
    .bind(Json(cleaned(tags)?))
    .execute()?;
    Ok(())
}

pub fn is_rich() -> Result<bool> {
    let found: Option<(bool,)> = statement("SELECT is_rich FROM habit WHERE person = $1")
        .bind(me()?.id)
        .one()?;
    Ok(found.is_some_and(|(is_rich,)| is_rich))
}

pub fn write_rich(is_rich: bool) -> Result<()> {
    statement(
        "INSERT INTO habit (person, is_rich) VALUES ($1, $2)
         ON CONFLICT (person) DO UPDATE SET is_rich = $2",
    )
    .bind(me()?.id)
    .bind(is_rich)
    .execute()?;
    Ok(())
}
