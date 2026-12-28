use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json, to_string};

use crate::access::{Access, PageAccess, Role};
use crate::document;
use crate::index;
use crate::language::refuse;
use crate::names::{Names, PersonRef};
use crate::notify;
use crate::social::{self, Given, ReactionRow};
use crate::tables::{Comment, NewComment};

const MOST_CHARACTERS: usize = 10_000;
const MOST_QUOTE: usize = 400;
const MOST_BLOCK: usize = 100;
const MOST_BYTES: usize = 48 * 1024;
const MOST_LISTED: i64 = 400 * 1024;
const LEARNT_AT_ONCE: i64 = 10;
const MOST_ROWS: i64 = 600;
const MOST_NAMED: usize = 500;
const REGRET: Duration = Duration::from_secs(86_400);

#[data]
pub struct CommentInput {
    #[serde(default)]
    pub parent: Option<Id>,
    pub body: Value,
    #[serde(default)]
    pub quote: Option<String>,
    #[serde(default)]
    pub block: Option<String>,
}

#[data]
pub struct CommentRow {
    pub id: Id,
    pub parent: Option<Id>,
    pub author: PersonRef,
    pub body: Value,
    pub quote: Option<String>,
    pub block: Option<String>,
    pub resolved_by: Option<String>,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub edited: bool,
    pub mine: bool,
    pub origin: Option<String>,
    pub reactions: Vec<ReactionRow>,
}

type Row = (
    Id,
    Option<Id>,
    String,
    Json<Value>,
    Option<String>,
    Option<Timestamp>,
    Option<String>,
    Timestamp,
    Option<Timestamp>,
    i64,
    Option<String>,
    Option<String>,
);

pub struct Remarks {
    rows: Vec<Row>,
    reactions: BTreeMap<i64, Vec<Given>>,
    pub are_cut: bool,
}

impl Remarks {
    pub fn on(page: Id, me: &str) -> Result<Self> {
        let mut rows: Vec<Row> = statement(
            "SELECT c.id, c.parent, c.author, c.body, c.quote, c.resolved_at, c.resolved_by, c.created_at, c.edited_at, one.total, c.block, c.origin
             FROM comment c JOIN (
                 SELECT id, coalesce(parent, id) AS thread, count(*) OVER () AS total,
                        sum(octet_length(body::text) + 600) OVER (ORDER BY coalesce(parent, id) DESC, id) AS size
                 FROM comment WHERE page = $1 AND deleted_at IS NULL) one ON one.id = c.id
             WHERE one.size <= $2 ORDER BY one.thread DESC, c.id LIMIT $3",
        )
        .bind(page)
        .bind(MOST_LISTED)
        .bind(MOST_ROWS)
        .rows()?;
        let are_cut = rows.first().is_some_and(|row| row.9 > rows.len() as i64);
        rows.sort_by_key(|row| row.0);
        let reactions = if rows.is_empty() {
            BTreeMap::new()
        } else {
            social::on_comments(page, me)?
        };
        Ok(Self {
            rows,
            reactions,
            are_cut,
        })
    }

    pub fn people(&self) -> impl Iterator<Item = &String> {
        let named = self
            .rows
            .iter()
            .flat_map(|row| [Some(&row.2), row.6.as_ref()]);
        let given = self.reactions.values().flatten();
        let given = given.flat_map(|(_, _, _, people)| people);
        named.flatten().chain(given.take(MOST_NAMED))
    }

    pub fn shown(mut self, names: &Names, me: &str) -> Vec<CommentRow> {
        let shown = self.rows.into_iter().map(|row| CommentRow {
            reactions: social::shown(
                self.reactions.remove(&row.0.get()).unwrap_or_default(),
                names,
            ),
            id: row.0,
            parent: row.1,
            mine: row.2 == me && row.11.is_none(),
            origin: row.11,
            author: names.person(&row.2),
            body: row.3.0,
            quote: row.4,
            block: row.10,
            resolved_at: row.5,
            resolved_by: row.6.map(|person| names.name(&person)),
            created_at: row.7,
            edited: row.8.is_some(),
        });
        shown.collect()
    }
}

pub fn check_body(body: &Value) -> Result<String> {
    document::check(body)?;
    let text = document::text_of(body);
    let length = text.chars().count();
    let is_light = to_string(body)?.len() <= MOST_BYTES;
    if is_light && length > 0 && length <= MOST_CHARACTERS {
        return Ok(text);
    }
    Err(refuse(
        "Write a comment of at most 10,000 characters",
        "Schreib einen Kommentar mit höchstens 10.000 Zeichen",
    ))
}

pub fn add(access: &Access, page: Id, input: CommentInput) -> Result<Id> {
    let found = access.page(page, Role::Comment)?;
    found.require_current()?;
    access.require_open_space(found.page.space, Role::Comment)?;
    let said = check_body(&input.body)?;
    if let Some(parent) = input.parent {
        let thread = kept(parent)?;
        if thread.page != page || thread.parent.is_some() {
            return Err(Error::not_found());
        }
    }
    let quote = input
        .quote
        .map(|quote| quote.trim().chars().take(MOST_QUOTE).collect::<String>());
    let quote = quote.filter(|quote| !quote.is_empty() && input.parent.is_none());
    let block = input
        .block
        .filter(|block| quote.is_some() && block.len() <= MOST_BLOCK);
    let made = Comment::insert(NewComment {
        page,
        parent: input.parent,
        author: access.me().to_owned(),
        body: Json(input.body),
        quote,
        block,
        resolved_at: None,
        resolved_by: None,
        created_at: Timestamp::now(),
        edited_at: None,
        origin: None,
        words: Some(index::line(&said)),
        said: Some(said),
        deleted_at: None,
        deleted_by: None,
    })?;
    tell(access, &found, &made)?;
    crate::live::text_changed(found.page.id)?;
    Ok(made.id)
}

pub struct Kept<'a> {
    pub page: Id,
    pub parent: Option<Id>,
    pub importer: &'a str,
    pub origin: String,
    pub body: Value,
    pub quote: &'a str,
    pub is_resolved: bool,
    pub at: Option<Timestamp>,
}

pub fn keep(kept: Kept) -> Result<Id> {
    let at = kept.at.unwrap_or_else(Timestamp::now);
    let quote: String = kept.quote.trim().chars().take(MOST_QUOTE).collect();
    let is_first = kept.parent.is_none();
    let said = document::text_of(&kept.body);
    let made = Comment::insert(NewComment {
        page: kept.page,
        parent: kept.parent,
        author: kept.importer.to_owned(),
        body: Json(kept.body),
        quote: Some(quote).filter(|quote| !quote.is_empty() && is_first),
        block: None,
        resolved_at: (kept.is_resolved && is_first).then_some(at),
        resolved_by: None,
        created_at: at,
        edited_at: None,
        origin: Some(kept.origin),
        words: Some(index::line(&said)),
        said: Some(said),
        deleted_at: None,
        deleted_by: None,
    })?;
    Ok(made.id)
}

fn tell(access: &Access, found: &PageAccess, made: &Comment) -> Result<()> {
    let page = &found.page;
    if page.published.is_none() {
        return Ok(());
    }
    let mentioned: BTreeSet<String> = document::extract(&made.body)
        .mentions
        .iter()
        .map(i64::to_string)
        .collect();
    notify::send(access, "mention", page, &page.title, &mentioned)?;
    let mut people = notify::page_watchers(page.id)?;
    people.insert(page.owner.clone());
    if let Some(parent) = made.parent {
        let rows: Vec<(String,)> =
            statement("SELECT DISTINCT author FROM comment WHERE (id = $1 OR parent = $1) AND deleted_at IS NULL")
                .bind(parent)
                .rows()?;
        people.extend(rows.into_iter().map(|(author,)| author));
    }
    let people = people.difference(&mentioned).cloned().collect();
    notify::send(access, "comment", page, &page.title, &people)
}

pub fn kept(id: Id) -> Result<Comment> {
    let one = Comment::find(id)?.filter(|one| one.deleted_at.is_none());
    one.ok_or_else(Error::not_found)
}

fn load(access: &Access, id: Id) -> Result<(Comment, PageAccess)> {
    let one = kept(id)?;
    let found = access.page(one.page, Role::View)?;
    access.require_open_space(found.page.space, Role::View)?;
    Ok((one, found))
}

pub fn edit(access: &Access, id: Id, body: Value) -> Result<Id> {
    let (one, found) = load(access, id)?;
    if one.origin.is_some() || one.author != access.me() || found.role < Role::Comment {
        return Err(Error::denied());
    }
    let said = check_body(&body)?;
    let page = one.page;
    Comment {
        body: Json(body),
        edited_at: Some(Timestamp::now()),
        words: Some(index::line(&said)),
        said: Some(said),
        ..one
    }
    .update()?;
    crate::live::text_changed(found.page.id)?;
    Ok(page)
}

pub fn learn_words() -> Result<bool> {
    let rows: Vec<(Id, Json<Value>)> =
        statement("SELECT id, body FROM comment WHERE said IS NULL ORDER BY id LIMIT $1")
            .bind(LEARNT_AT_ONCE)
            .rows()?;
    let learnt = rows.iter().map(|(id, body)| {
        let said = document::text_of(&body.0);
        json!({"id": id, "words": index::line(&said), "said": said})
    });
    let learnt: Vec<Value> = learnt.collect();
    if learnt.is_empty() {
        return Ok(false);
    }
    statement(
        "UPDATE comment SET said = one.value ->> 'said', words = one.value ->> 'words'
         FROM jsonb_array_elements($1) one WHERE comment.id = (one.value ->> 'id')::bigint",
    )
    .bind(Json(json!(learnt)))
    .execute()?;
    Ok(true)
}

pub fn delete(access: &Access, id: Id) -> Result<Id> {
    let (one, found) = load(access, id)?;
    if one.author != access.me() && found.role < Role::Admin {
        return Err(Error::denied());
    }
    statement(
        "UPDATE comment SET deleted_at = $2, deleted_by = $3 WHERE (id = $1 OR parent = $1) AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(Timestamp::now())
    .bind(access.me().to_owned())
    .execute()?;
    crate::live::text_changed(found.page.id)?;
    Ok(one.page)
}

pub fn bring_back(access: &Access, id: Id) -> Result<()> {
    let one = Comment::find(id)?.filter(|one| one.deleted_by.as_deref() == Some(access.me()));
    let one = one.ok_or_else(Error::not_found)?;
    access.page(one.page, Role::View)?;
    if let Some(parent) = one.parent {
        kept(parent)?;
    }
    statement(
        "UPDATE comment SET deleted_at = NULL, deleted_by = NULL WHERE (id = $1 OR parent = $1) AND deleted_at = $2",
    )
    .bind(id)
    .bind(one.deleted_at)
    .execute()?;
    crate::live::text_changed(one.page)
}

pub fn forget_deleted() -> Result<()> {
    statement("DELETE FROM comment WHERE deleted_at < $1")
        .bind(Timestamp::now().minus(REGRET))
        .execute()?;
    Ok(())
}

pub fn resolve(access: &Access, id: Id, resolved: bool) -> Result<Id> {
    let (one, found) = load(access, id)?;
    if found.role < Role::Comment {
        return Err(Error::denied());
    }
    if one.parent.is_some() {
        return Err(refuse(
            "Resolve the thread, not a reply",
            "Erledige das Gespräch, nicht eine Antwort",
        ));
    }
    let page = one.page;
    Comment {
        resolved_at: resolved.then(Timestamp::now),
        resolved_by: resolved.then(|| access.me().to_owned()),
        ..one
    }
    .update()?;
    crate::live::text_changed(found.page.id)?;
    Ok(page)
}
