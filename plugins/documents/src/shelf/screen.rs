use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::files::{self, Entry};
use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use super::Wanted;
use super::about::{About, about};
use super::labels::{Groups, Named, groups};
use super::list::{Hit, SHOWN, State, find, state};
use super::passage::{Passage, passages};
use super::views::{Kept, views};
use crate::filing::{Plan, Proposal, SetUp, filing, proposals};
use crate::format::{Look, look as look_of};
use crate::inbox::{Inbox, desk};
use crate::languages::{self, Outdated};
use crate::own::{Held, OwnField, fields, held};
use crate::rules::{Workflow, rules};
use crate::source::{is_full, is_gone, is_missing, look, look_again};
use crate::words::Words;

const MOST_PLACES: i64 = 1_000;

#[data]
pub struct Row {
    pub id: i64,
    pub file: String,
    pub version: String,
    pub name: String,
    pub look: Look,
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
    pub filing: Option<Proposal>,
    pub own: Vec<Held>,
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
    pub full: bool,
    pub outdated: Option<Outdated>,
    pub folders: Vec<Folder>,
    pub senders: Vec<Named>,
    pub kinds: Vec<Named>,
    pub tags: Vec<Named>,
    pub fields: Vec<OwnField>,
    pub views: Vec<Kept>,
    pub rules: Vec<Workflow>,
    pub desk: Option<Inbox>,
    pub filing: Option<SetUp>,
}

pub fn screen(wanted: Wanted) -> Result<Answer> {
    let person = me()?.id;
    let checking = look()?;
    let words = Words::of(&wanted.words);
    let (hits, entries) = seen(&person, &wanted, &words)?;
    let Groups {
        senders,
        kinds,
        tags,
    } = groups(&person)?;
    let papers: Vec<(i64, String)> = hits.iter().map(|hit| (hit.id, hit.file.clone())).collect();
    let plan = filing(&person)?;
    let page = show(&Shelf {
        total: hits.first().map_or(0, |hit| hit.total),
        rows: rows(&person, hits, (&entries, plan.as_ref()), &words)?,
        shown: SHOWN,
        state: state(&person)?,
        checking,
        full: is_full(&person)?,
        outdated: languages::outdated(&person)?,
        folders: folders(&person)?,
        senders,
        kinds,
        tags,
        fields: fields(&person)?,
        views: views(&person)?,
        rules: rules(&person)?,
        desk: desk(&person)?,
        filing: plan.map(|plan| SetUp {
            name: plan.name,
            pattern: plan.text,
        }),
        wanted,
    })?;
    let give = |page: Answer, (id, file): &(i64, String)| {
        page.drive_file(&format!("paper-{id}"), file, Presentation::Inline)
    };
    Ok(papers.iter().fold(page, give))
}

type Entries = BTreeMap<String, Entry>;

fn put_away(person: &str, gone: Vec<i64>, closed: Vec<i64>) -> Result<()> {
    if !gone.is_empty() {
        statement(
            r#"UPDATE "document" SET "place" = 0, "lost" = $3 WHERE "person" = $1
               AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e)"#,
        )
        .bind(person.to_owned())
        .bind(Json(gone))
        .bind(Timestamp::now())
        .execute()?;
        look_again()?;
    }
    if !closed.is_empty() {
        statement(
            r#"UPDATE "place" SET "mixed" = true, "checked" = $3, "asked" = $4
               WHERE "person" = $1 AND "id" IN (SELECT d."place" FROM "document" d WHERE d."id" IN
                   (SELECT e::bigint FROM jsonb_array_elements_text($2) AS e))"#,
        )
        .bind(person.to_owned())
        .bind(Json(closed))
        .bind(Timestamp::from_unix_seconds(0))
        .bind(Timestamp::now())
        .execute()?;
    }
    Ok(())
}

fn seen(person: &str, wanted: &Wanted, words: &Words) -> Result<(Vec<Hit>, Entries)> {
    let hits = find(person, wanted, words)?;
    let mut entries = Entries::new();
    let (mut gone, mut closed) = (Vec::new(), Vec::new());
    for hit in &hits {
        match files::get(&hit.file) {
            Ok(entry) => {
                entries.insert(hit.file.clone(), entry);
            }
            Err(error) if is_gone(&error) => gone.push(hit.id),
            Err(error) if is_missing(&error) => closed.push(hit.id),
            Err(error) => return Err(error),
        }
    }
    if gone.is_empty() && closed.is_empty() {
        return Ok((hits, entries));
    }
    put_away(person, gone, closed)?;
    let mut hits = find(person, wanted, words)?;
    hits.retain(|hit| entries.contains_key(&hit.file));
    Ok((hits, entries))
}

fn rows(
    person: &str,
    hits: Vec<Hit>,
    (entries, plan): (&Entries, Option<&Plan>),
    words: &Words,
) -> Result<Vec<Row>> {
    let writable = hits.iter().filter_map(|hit| {
        let entry = entries.get(&hit.file)?;
        Some((hit.id, entry.writable))
    });
    let mut filed = match plan {
        Some(plan) => proposals(person, plan, &writable.collect())?,
        None => BTreeMap::new(),
    };
    let papers: Vec<i64> = hits.iter().map(|hit| hit.paper).collect();
    let mut found: BTreeMap<i64, Passage> = passages(&papers, words)?.into_iter().collect();
    let ids: Vec<i64> = hits.iter().map(|hit| hit.id).collect();
    let tagged: Vec<(i64, i64)> = statement(
        r#"SELECT "document", "label" FROM "tagged"
           WHERE "document" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(ids.clone()))
    .rows()?;
    let mut told = about(&ids)?;
    let mut own = held(&ids)?;
    let rows = hits.into_iter().map(|hit| Row {
        tags: tagged
            .iter()
            .filter(|(document, _)| *document == hit.id)
            .map(|(_, label)| *label)
            .collect(),
        version: entries
            .get(&hit.file)
            .map(|entry| entry.version.clone())
            .unwrap_or_default(),
        passage: found.remove(&hit.paper),
        about: told.remove(&hit.id).unwrap_or_default(),
        filing: filed.remove(&hit.id),
        own: own.remove(&hit.id).unwrap_or_default(),
        id: hit.id,
        file: hit.file,
        look: look_of(&hit.name),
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
           WHERE p."person" = $1 AND NOT s."is_out" AND (NOT p."mixed" OR p."checked" > $2)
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
