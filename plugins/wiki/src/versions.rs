use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::{Access, Role};
use crate::document::{Extract, extract};
use crate::language::refuse;
use crate::names::{Names, PersonRef};
use crate::tables::{
    NewPageLink, NewPageVersion, NewVersionAuthor, PageLink, PageVersion, VersionAuthor, WikiPage,
};
use crate::{content, excerpts, index, tasks};

pub const RESTORED: &str = "restored:";
pub const IMPORTED: &str = "imported:";
const EXCERPT: usize = 240;
const MOST_LISTED: i64 = 500;

#[data]
pub struct VersionRow {
    pub number: i32,
    pub title: String,
    pub author: PersonRef,
    pub with: Vec<PersonRef>,
    pub created_at: Timestamp,
    pub summary: String,
    pub restored: Option<i32>,
    pub imported: bool,
    pub origin: Option<String>,
}

pub struct Old {
    pub title: String,
    pub doc: Value,
    pub at: Option<Timestamp>,
    pub origin: String,
    pub note: String,
}

#[derive(Clone, Copy)]
pub struct Authors<'a> {
    pub first: &'a str,
    pub with: &'a [String],
}

impl<'a> Authors<'a> {
    pub fn only(first: &'a str) -> Self {
        Self { first, with: &[] }
    }
}

pub fn write(
    page: &WikiPage,
    by: Authors,
    title: &str,
    doc: &Value,
    summary: &str,
) -> Result<(i32, Extract)> {
    statement("SELECT id FROM wiki_page WHERE id = $1 FOR UPDATE")
        .bind(page.id)
        .one::<(Id,)>()?;
    let last: Option<(i32,)> =
        statement("SELECT coalesce(max(number), 0) FROM page_version WHERE page = $1")
            .bind(page.id)
            .one()?;
    let number = last.map_or(0, |(number,)| number) + 1;
    excerpts::follow(page.id, number - 1, doc)?;
    let now = Timestamp::now();
    let version = PageVersion::insert(NewPageVersion {
        page: page.id,
        number,
        title: title.to_owned(),
        doc: Json(doc.clone()),
        author: by.first.to_owned(),
        created_at: now,
        summary: summary.to_owned(),
    })?;
    if !by.with.is_empty() {
        let others = by.with.iter().map(|person| NewVersionAuthor {
            version: version.id,
            person: person.clone(),
        });
        VersionAuthor::insert_all(others)?;
    }
    let found = extract(doc);
    let excerpt: String = found.text.chars().take(EXCERPT).collect();
    statement(
        "UPDATE wiki_page SET title = $2, excerpt = $3, published = $4, editor = $5, edited_at = $6,
             posted_at = CASE WHEN is_post THEN coalesce(posted_at, $6) END WHERE id = $1",
    )
    .bind(page.id)
    .bind(title.to_owned())
    .bind(excerpt)
    .bind(number)
    .bind(by.first.to_owned())
    .bind(now)
    .execute()?;
    write_links(page.id, &found)?;
    tasks::write(page.id, doc, number == 1)?;
    index::write_text(page.id, title, &found.text)?;
    Ok((number, found))
}

pub fn keep_old(page: Id, importer: &str, all: Vec<Old>) -> Result<()> {
    for (at, old) in all.into_iter().enumerate() {
        PageVersion::insert(NewPageVersion {
            page,
            number: i32::try_from(at)? + 1,
            title: old.title,
            doc: Json(old.doc),
            author: importer.to_owned(),
            created_at: old.at.unwrap_or_else(Timestamp::now),
            summary: format!("{IMPORTED}{}\n{}", old.origin.replace('\n', " "), old.note),
        })?;
    }
    Ok(())
}

pub fn own_words(note: &str) -> String {
    let mut words = note.trim();
    while let Some(rest) = [RESTORED, IMPORTED]
        .iter()
        .find_map(|mark| words.strip_prefix(mark))
    {
        words = rest.trim_start();
    }
    words.to_owned()
}

fn told(summary: String) -> (bool, Option<String>, String) {
    let Some(rest) = summary.strip_prefix(IMPORTED) else {
        return (false, None, summary);
    };
    match rest.split_once('\n') {
        Some((origin, note)) => (true, Some(origin.to_owned()), note.to_owned()),
        None => (true, None, summary),
    }
}

fn write_links(page: Id, found: &Extract) -> Result<()> {
    statement("DELETE FROM page_link WHERE source = $1")
        .bind(page)
        .execute()?;
    let wanted = found.links.iter().filter(|id| **id != page.get());
    let targets = WikiPage::query()
        .filter(WikiPage::ID.is_in(wanted.map(|id| Id::from(*id)).take(500)))
        .all()?;
    PageLink::insert_all(targets.into_iter().map(|target| NewPageLink {
        source: page,
        target: target.id,
    }))?;
    Ok(())
}

pub fn find(page: Id, number: i32) -> Result<PageVersion> {
    PageVersion::query()
        .filter(PageVersion::PAGE.eq(page))
        .filter(PageVersion::NUMBER.eq(number))
        .first()?
        .ok_or_else(Error::not_found)
}

pub fn near(page: Id, number: i32) -> Result<PageVersion> {
    let found: Option<(i32,)> = statement(
        "SELECT number FROM page_version WHERE page = $1
         ORDER BY number > $2, abs(number - $2) LIMIT 1",
    )
    .bind(page)
    .bind(number)
    .one()?;
    find(page, found.ok_or_else(Error::not_found)?.0)
}

pub fn delete(access: &Access, page: Id, number: i32) -> Result<()> {
    let found = access.page(page, Role::Admin)?;
    access.require_open_space(found.page.space, Role::Admin)?;
    if found.page.published == Some(number) {
        return Err(refuse(
            "The current version stays. Restore another one first",
            "Die aktuelle Version bleibt. Stelle zuerst eine andere wieder her",
        ));
    }
    PageVersion::delete(find(page, number)?.id)?;
    Ok(())
}

pub fn co_authors(page: Id, number: Option<i32>) -> Result<Vec<(i32, String)>> {
    statement(
        "SELECT v.number, w.person FROM version_author w JOIN page_version v ON v.id = w.version
         WHERE v.page = $1 AND ($2::integer IS NULL OR v.number = $2) ORDER BY w.id",
    )
    .bind(page)
    .bind(number)
    .rows()
}

pub fn list(page: Id) -> Result<Vec<VersionRow>> {
    let rows: Vec<(i32, String, String, Timestamp, String)> = statement(
        "SELECT number, title, author, created_at, summary FROM page_version WHERE page = $1 ORDER BY number DESC LIMIT $2",
    )
    .bind(page)
    .bind(MOST_LISTED)
    .rows()?;
    let with = co_authors(page, None)?;
    let people = rows.iter().map(|row| &row.2);
    let names = Names::of(people.chain(with.iter().map(|(_, person)| person)))?;
    let shown = rows
        .into_iter()
        .map(|(number, title, author, created_at, words)| {
            let restored = words.strip_prefix(RESTORED);
            let restored = restored.and_then(|number| number.parse().ok());
            let (imported, origin, summary) = told(words);
            let with = with.iter().filter(|(found, _)| *found == number);
            VersionRow {
                number,
                title,
                author: names.person(&author),
                with: with.map(|(_, person)| names.person(person)).collect(),
                created_at,
                restored,
                imported,
                origin,
                summary,
            }
        });
    Ok(shown.collect())
}

pub fn restore(access: &Access, page: Id, number: i32, expected: Option<i32>) -> Result<i32> {
    access.editable(page)?;
    let old = find(page, number)?;
    let input = crate::inputs::PublishInput {
        title: old.title,
        doc: old.doc.0,
        expected,
        summary: format!("{RESTORED}{number}"),
        quiet: false,
    };
    let made = content::bring_out(access, page, input, &[])?;
    crate::together::start_again(page)?;
    Ok(made)
}
