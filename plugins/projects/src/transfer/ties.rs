use std::collections::{HashMap, HashSet};

use acloud::prelude::*;

use super::columns;
use super::reading::Reading;
use super::store;
use crate::tables::{IssueLink, NewIssueLink};

const ROWS_AT_ONCE: usize = 5000;
const THERE: &str = r#"SELECT l."id", l."from_id", l."to_id", l."kind" FROM "issue_link" l
    JOIN "issue" i ON i."id" = l."from_id"
    WHERE i."project_id" = $1 AND l."id" > $2 ORDER BY l."id" LIMIT 5000"#;

fn kind_of(name: &str) -> &'static str {
    match name {
        "blocks" | "blocker" => "blocks",
        "duplicate" | "duplicates" => "duplicates",
        "cloners" | "clones" => "clones",
        _ => "relates",
    }
}

fn ends(kind: &str, is_inward: bool, own: i64, other: i64) -> (i64, i64) {
    match (kind, is_inward) {
        ("relates", _) => (own.min(other), own.max(other)),
        (_, true) => (other, own),
        (_, false) => (own, other),
    }
}

type Link = (i64, i64, String);

fn there(project: i64) -> Result<HashSet<Link>> {
    let mut found = HashSet::new();
    let mut last = 0;
    loop {
        let rows: Vec<(i64, i64, i64, String)> = acloud::db::statement(THERE)
            .bind(project)
            .bind(last)
            .rows()?;
        let is_full = rows.len() == ROWS_AT_ONCE;
        last = rows.last().map_or(last, |row| row.0);
        found.extend(rows.into_iter().map(|(_, from, to, kind)| (from, to, kind)));
        if !is_full {
            return Ok(found);
        }
    }
}

fn is_there(held: &HashSet<Link>, (from, to, kind): &(i64, i64, &'static str)) -> bool {
    held.contains(&(*from, *to, (*kind).to_owned()))
}

pub fn tie(reading: &mut Reading<'_>) -> Result<()> {
    let rows = 0..reading.sheet.rows.len();
    let mut wanted = Vec::new();
    for row in rows {
        for (title, key) in reading.sheet.cells(row, "link") {
            let Some((is_inward, name)) = columns::direction(title) else {
                continue;
            };
            let other = reading.numbered(key);
            wanted.push((row, key.to_owned(), kind_of(&name), is_inward, other));
        }
    }
    if wanted.is_empty() {
        return Ok(());
    }
    let own = wanted.iter().map(|one| reading.numbers.of(one.0));
    let others = wanted.iter().filter_map(|one| one.4);
    let numbers: HashSet<i64> = own.chain(others).collect();
    let held: HashMap<i64, store::Held> = store::among(reading.project.id.get(), &numbers)?;
    let id = |number: i64| held.get(&number).map(|held| held.id);
    let mut seen = HashSet::new();
    let mut left = Vec::new();
    for (row, key, kind, is_inward, other) in wanted {
        let Some(own) = id(reading.numbers.of(row)) else {
            continue;
        };
        match other.and_then(id).filter(|other| *other != own) {
            Some(other) => {
                let (from, to) = ends(kind, is_inward, own, other);
                seen.insert((from, to, kind));
            }
            None => left.push((row, key)),
        }
    }
    let held = there(reading.project.id.get())?;
    let mut links: Vec<_> = seen
        .into_iter()
        .filter(|link| !is_there(&held, link))
        .collect();
    links.sort_unstable();
    IssueLink::insert_all(
        links
            .into_iter()
            .map(|(from_id, to_id, kind)| NewIssueLink {
                from_id,
                to_id,
                kind: kind.to_owned(),
            }),
    )?;
    for (row, key) in left {
        reading.note(
            row,
            &format!("The link to {key} was left out, it is not in this project."),
            &format!("Die Verknüpfung zu {key} fehlt, der Vorgang ist nicht in diesem Projekt."),
        );
    }
    Ok(())
}
