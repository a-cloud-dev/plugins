use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use super::Wanted;
use super::about::{About, about};
use super::labels::{Groups, Named, groups};
use super::list::{Hit, SHOWN, State, find, state};
use super::passage::{Passage, passages};
use super::views::{Kept, views};
use crate::archive::{Numbered, Numbers, archive, numbered};
use crate::due::{Due, dues};
use crate::filing::{Plan, Proposal, SetUp, filing, proposals, writable};
use crate::format::{Look, look as look_of};
use crate::inbox::{Inbox, desk};
use crate::languages::{self, Outdated};
use crate::notes::counts;
use crate::own::{Held, OwnField, fields, held};
use crate::rules::{Workflow, rules};
use crate::search::Search;
use crate::source::{REACH, Reach, is_full, look, look_again, lose, reach, sight};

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
    pub archived: Option<Numbered>,
    pub due: Option<Due>,
    pub notes: i64,
}

#[data]
pub struct Folder {
    pub id: i64,
    pub source: i64,
    pub name: String,
    pub root: bool,
    pub reach: bool,
}

#[acloud::view]
pub struct Shelf {
    pub wanted: Wanted,
    pub rows: Vec<Row>,
    pub total: i64,
    pub shown: i64,
    pub cut: bool,
    pub state: State,
    pub checking: bool,
    pub full: bool,
    pub outdated: Option<Outdated>,
    pub reach: Reach,
    pub folders: Vec<Folder>,
    pub senders: Vec<Named>,
    pub kinds: Vec<Named>,
    pub tags: Vec<Named>,
    pub fields: Vec<OwnField>,
    pub views: Vec<Kept>,
    pub rules: Vec<Workflow>,
    pub desk: Option<Inbox>,
    pub filing: Option<SetUp>,
    pub archive: Option<Numbers>,
}

pub fn screen(wanted: Wanted) -> Result<Answer> {
    let person = me()?.id;
    let checking = look()?;
    let search = Search::wanted(&person, &wanted)?;
    let hits = seen(&person, &wanted, &search)?;
    let Groups {
        senders,
        kinds,
        tags,
    } = groups(&person)?;
    let papers: Vec<(i64, String)> = hits.iter().map(|hit| (hit.id, hit.file.clone())).collect();
    let plan = filing(&person)?;
    let archive = archive(&person)?;
    let page = show(&Shelf {
        total: hits.first().map_or(0, |hit| hit.total),
        rows: rows(
            &person,
            hits,
            (plan.as_ref(), archive.as_ref()),
            &search.words,
        )?,
        shown: SHOWN,
        cut: search.is_cut,
        state: state(&person)?,
        checking,
        full: is_full(&person)?,
        reach: reach(&person)?,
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
        archive,
        wanted,
    })?;
    let give = |page: Answer, (id, file): &(i64, String)| {
        page.drive_file(&format!("paper-{id}"), file, Presentation::Inline)
    };
    Ok(papers.iter().fold(page, give))
}

fn put_away(person: &str, gone: Vec<(i64, String)>, closed: Vec<i64>) -> Result<()> {
    if !gone.is_empty() {
        lose(&gone)?;
        look_again()?;
    }
    if !closed.is_empty() {
        statement(
            r#"UPDATE "place" SET "mixed" = true, "checked" = $3, "asked" = $4
               WHERE "person" = $1 AND "id" IN (SELECT abs(d."place") FROM "document" d WHERE d."id" IN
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

fn seen(person: &str, wanted: &Wanted, search: &Search) -> Result<Vec<Hit>> {
    let hits = find(person, wanted, search)?;
    let files: Vec<String> = hits.iter().map(|hit| hit.file.clone()).collect();
    let sight = sight(&files)?;
    if hits.iter().all(|hit| sight.open.contains(&hit.file)) {
        return Ok(hits);
    }
    let gone = hits.iter().filter(|hit| sight.gone.contains(&hit.file));
    let gone = gone.map(|hit| (hit.id, hit.file.clone())).collect();
    let closed = hits.iter().filter(|hit| sight.closed.contains(&hit.file));
    put_away(person, gone, closed.map(|hit| hit.id).collect())?;
    let mut hits = find(person, wanted, search)?;
    hits.retain(|hit| sight.open.contains(&hit.file));
    Ok(hits)
}

fn rows(
    person: &str,
    hits: Vec<Hit>,
    (plan, archive): (Option<&Plan>, Option<&Numbers>),
    words: &[String],
) -> Result<Vec<Row>> {
    let files = hits.iter().map(|hit| (hit.id, hit.file.clone()));
    let mut filed = match plan {
        Some(plan) => proposals(person, plan, &writable(files.collect())?)?,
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
    let mut dues = dues(&ids)?;
    let mut noted = counts(&ids)?;
    let mut numbers = match archive {
        Some(archive) => numbered(archive, &ids)?,
        None => BTreeMap::new(),
    };
    let rows = hits.into_iter().map(|hit| Row {
        tags: tagged
            .iter()
            .filter(|(document, _)| *document == hit.id)
            .map(|(_, label)| *label)
            .collect(),
        version: hit.version,
        passage: found.remove(&hit.paper),
        about: told.remove(&hit.id).unwrap_or_default(),
        filing: filed.remove(&hit.id),
        own: own.remove(&hit.id).unwrap_or_default(),
        archived: numbers.remove(&hit.id),
        due: dues.remove(&hit.id),
        notes: noted.remove(&hit.id).unwrap_or_default(),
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
    let rows: Vec<(i64, i64, String, bool, bool)> = statement(
        r#"SELECT p."id", p."source", p."name", p."folder" = s."folder", p."folder" = $4 FROM "place" p
           JOIN "source" s ON s."id" = p."source"
           WHERE p."person" = $1 AND NOT s."is_out" AND (NOT p."mixed" OR p."checked" > $2)
           ORDER BY s."name", s."id", p."name" LIMIT $3"#,
    )
    .bind(person.to_owned())
    .bind(crate::source::fresh())
    .bind(MOST_PLACES)
    .bind(REACH.to_owned())
    .rows()?;
    let folders = rows
        .into_iter()
        .map(|(id, source, name, root, reach)| Folder {
            id,
            source,
            name,
            root,
            reach,
        });
    Ok(folders.collect())
}
