use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::files;
use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use super::Wanted;
use super::about::{About, about};
use super::labels::{Groups, Named, groups};
use super::list::{Hit, SHOWN, State, find, state};
use super::passage::{Passage, passages};
use super::views::{Kept, views};
use crate::inbox::desk;
use crate::order::{Rule, rules};
use crate::source::{is_missing, look, look_again};
use crate::words::Words;

const MOST_PLACES: i64 = 1_000;

#[data]
pub struct Row {
    pub id: i64,
    pub file: String,
    pub version: String,
    pub name: String,
    pub date: String,
    pub state: String,
    pub reason: Option<String>,
    pub pages: i64,
    pub sender: Option<i64>,
    pub kind: Option<i64>,
    pub tags: Vec<i64>,
    pub about: About,
    pub copies: i64,
    pub passage: Option<Passage>,
}

#[data]
pub struct Folder {
    pub id: i64,
    pub source: i64,
    pub name: String,
    pub root: bool,
}

#[acloud::view]
pub struct Shelf {
    pub wanted: Wanted,
    pub rows: Vec<Row>,
    pub total: i64,
    pub shown: i64,
    pub state: State,
    pub checking: bool,
    pub folders: Vec<Folder>,
    pub senders: Vec<Named>,
    pub kinds: Vec<Named>,
    pub tags: Vec<Named>,
    pub views: Vec<Kept>,
    pub rules: Vec<Rule>,
    pub desk: Option<String>,
}

pub fn screen(wanted: Wanted) -> Result<Answer> {
    let person = me()?.id;
    let checking = look()?;
    let words = Words::of(&wanted.words);
    let (hits, versions) = seen(&person, &wanted, &words)?;
    let Groups {
        senders,
        kinds,
        tags,
    } = groups(&person)?;
    let papers: Vec<(i64, String)> = hits.iter().map(|hit| (hit.id, hit.file.clone())).collect();
    let page = show(&Shelf {
        total: hits.first().map_or(0, |hit| hit.total),
        rows: rows(hits, &versions, &words)?,
        shown: SHOWN,
        state: state(&person)?,
        checking,
        folders: folders(&person)?,
        senders,
        kinds,
        tags,
        views: views(&person)?,
        rules: rules(&person)?,
        desk: desk(&person)?,
        wanted,
    })?;
    let give = |page: Answer, (id, file): &(i64, String)| {
        page.drive_file(&format!("paper-{id}"), file, Presentation::Inline)
    };
    Ok(papers.iter().fold(page, give))
}

type Versions = BTreeMap<String, String>;

fn seen(person: &str, wanted: &Wanted, words: &Words) -> Result<(Vec<Hit>, Versions)> {
    let hits = find(person, wanted, words)?;
    let mut versions = Versions::new();
    let mut gone = Vec::new();
    for hit in &hits {
        match files::get(&hit.file) {
            Ok(entry) => {
                versions.insert(hit.file.clone(), entry.version);
            }
            Err(error) if is_missing(&error) => gone.push(hit.id),
            Err(error) => return Err(error),
        }
    }
    if gone.is_empty() {
        return Ok((hits, versions));
    }
    statement(
        r#"UPDATE "document" SET "place" = 0, "lost" = $3 WHERE "person" = $1
           AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
    )
    .bind(person.to_owned())
    .bind(Json(gone))
    .bind(Timestamp::now())
    .execute()?;
    look_again()?;
    let mut hits = find(person, wanted, words)?;
    hits.retain(|hit| versions.contains_key(&hit.file));
    Ok((hits, versions))
}

fn rows(hits: Vec<Hit>, versions: &Versions, words: &Words) -> Result<Vec<Row>> {
    let mut found: BTreeMap<i64, Passage> = passages(&hits, words)?.into_iter().collect();
    let ids: Vec<i64> = hits.iter().map(|hit| hit.id).collect();
    let tagged: Vec<(i64, i64)> = statement(
        r#"SELECT "document", "label" FROM "tagged"
           WHERE "document" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(ids.clone()))
    .rows()?;
    let mut told = about(&ids)?;
    let rows = hits.into_iter().map(|hit| Row {
        tags: tagged
            .iter()
            .filter(|(document, _)| *document == hit.id)
            .map(|(_, label)| *label)
            .collect(),
        version: versions.get(&hit.file).cloned().unwrap_or_default(),
        passage: found.remove(&hit.paper),
        about: told.remove(&hit.id).unwrap_or_default(),
        id: hit.id,
        file: hit.file,
        name: hit.name,
        date: hit.date,
        state: hit.state,
        reason: hit.reason,
        pages: hit.pages,
        sender: hit.sender,
        kind: hit.kind,
        copies: hit.copies,
    });
    Ok(rows.collect())
}

fn folders(person: &str) -> Result<Vec<Folder>> {
    let rows: Vec<(i64, i64, String, bool)> = statement(
        r#"SELECT p."id", p."source", p."name", p."folder" = s."folder" FROM "place" p
           JOIN "source" s ON s."id" = p."source"
           WHERE p."person" = $1 AND (p."folder" = s."folder" OR NOT p."mixed" OR p."checked" > $2)
           ORDER BY s."name", s."id", p."name" LIMIT $3"#,
    )
    .bind(person.to_owned())
    .bind(crate::source::fresh())
    .bind(MOST_PLACES)
    .rows()?;
    let folders = rows.into_iter().map(|(id, source, name, root)| Folder {
        id,
        source,
        name,
        root,
    });
    Ok(folders.collect())
}
