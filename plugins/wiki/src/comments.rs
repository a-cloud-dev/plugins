use std::collections::BTreeSet;

use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, to_string};

use crate::access::{Access, PageAccess, Role};
use crate::document;
use crate::language::refuse;
use crate::names::{Names, PersonRef};
use crate::notify;
use crate::tables::{Comment, NewComment};

const MOST_CHARACTERS: usize = 10_000;
const MOST_QUOTE: usize = 400;
const MOST_BYTES: usize = 48 * 1024;
const MOST_LISTED: i64 = 400 * 1024;

#[data]
pub struct CommentInput {
    #[serde(default)]
    pub parent: Option<Id>,
    pub body: Value,
    #[serde(default)]
    pub quote: Option<String>,
}

#[data]
pub struct CommentRow {
    pub id: Id,
    pub parent: Option<Id>,
    pub author: PersonRef,
    pub body: Value,
    pub quote: Option<String>,
    pub resolved_by: Option<String>,
    pub resolved_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub edited: bool,
    pub mine: bool,
}

pub fn list(page: Id, me: &str) -> Result<(Vec<CommentRow>, bool)> {
    let kept: Vec<(Id, bool)> = statement(
        "SELECT id, size > $2 FROM (
             SELECT id, coalesce(parent, id) AS thread, sum(octet_length(body::text) + 600)
                 OVER (ORDER BY coalesce(parent, id) DESC, id) AS size
             FROM comment WHERE page = $1) one
         ORDER BY thread DESC, id LIMIT 600",
    )
    .bind(page)
    .bind(MOST_LISTED)
    .rows()?;
    let is_cut = kept.iter().any(|(_, over)| *over);
    let ids: Vec<Id> = kept
        .into_iter()
        .filter(|(_, over)| !over)
        .map(|(id, _)| id)
        .collect();
    let found = Comment::query()
        .filter(Comment::PAGE.eq(page))
        .filter(Comment::ID.is_in(ids))
        .order_by(Comment::ID)
        .all()?;
    let names = Names::of(
        found
            .iter()
            .flat_map(|one| [Some(&one.author), one.resolved_by.as_ref()])
            .flatten(),
    )?;
    let shown = found.into_iter().map(|one| CommentRow {
        id: one.id,
        parent: one.parent,
        mine: one.author == me,
        author: names.person(&one.author),
        body: one.body.0,
        quote: one.quote,
        resolved_by: one.resolved_by.map(|person| names.name(&person)),
        resolved_at: one.resolved_at,
        created_at: one.created_at,
        edited: one.edited_at.is_some(),
    });
    Ok((shown.collect(), is_cut))
}

fn check_body(body: &Value) -> Result<String> {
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
    check_body(&input.body)?;
    if let Some(parent) = input.parent {
        let thread = Comment::get(parent)?;
        if thread.page != page || thread.parent.is_some() {
            return Err(Error::not_found());
        }
    }
    let quote = input
        .quote
        .map(|quote| quote.trim().chars().take(MOST_QUOTE).collect::<String>());
    let made = Comment::insert(NewComment {
        page,
        parent: input.parent,
        author: access.me().to_owned(),
        body: Json(input.body),
        quote: quote.filter(|quote| !quote.is_empty() && input.parent.is_none()),
        resolved_at: None,
        resolved_by: None,
        created_at: Timestamp::now(),
        edited_at: None,
    })?;
    tell(access, &found, &made)?;
    acloud::live::changed(Subject::new("space", found.page.space))?;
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
            statement("SELECT DISTINCT author FROM comment WHERE id = $1 OR parent = $1")
                .bind(parent)
                .rows()?;
        people.extend(rows.into_iter().map(|(author,)| author));
    }
    let people = people.difference(&mentioned).cloned().collect();
    notify::send(access, "comment", page, &page.title, &people)
}

fn load(access: &Access, id: Id) -> Result<(Comment, PageAccess)> {
    let one = Comment::get(id)?;
    let found = access.page(one.page, Role::View)?;
    access.require_open_space(found.page.space, Role::View)?;
    Ok((one, found))
}

pub fn edit(access: &Access, id: Id, body: Value) -> Result<Id> {
    let (one, found) = load(access, id)?;
    if one.author != access.me() || found.role < Role::Comment {
        return Err(Error::denied());
    }
    check_body(&body)?;
    let page = one.page;
    Comment {
        body: Json(body),
        edited_at: Some(Timestamp::now()),
        ..one
    }
    .update()?;
    acloud::live::changed(Subject::new("space", found.page.space))?;
    Ok(page)
}

pub fn delete(access: &Access, id: Id) -> Result<Id> {
    let (one, found) = load(access, id)?;
    if one.author != access.me() && found.role < Role::Admin {
        return Err(Error::denied());
    }
    Comment::delete(id)?;
    acloud::live::changed(Subject::new("space", found.page.space))?;
    Ok(one.page)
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
    acloud::live::changed(Subject::new("space", found.page.space))?;
    Ok(page)
}
