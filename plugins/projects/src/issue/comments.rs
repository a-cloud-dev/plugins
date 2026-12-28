use std::collections::HashMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::reactions::{self, ReactionView};
use super::{Loaded, archive, held_by, load, watch};
use crate::access::{self, Level};
use crate::names::{self, Names};
use crate::project::members;
use crate::project::rights::Right;
use crate::secrecy;
use crate::tables::{Comment, Issue, NewComment};
use crate::{dates, fail, rich, rules, signals};

const COMMENT_LIMIT: usize = 500;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct CommentView {
    pub id: i64,
    pub author_id: String,
    pub author_name: Option<String>,
    pub body: Value,
    pub body_text: String,
    pub created_at: i64,
    pub edited_at: Option<i64>,
    pub audience: Option<i32>,
    pub answers_id: Option<i64>,
    pub reactions: Vec<ReactionView>,
}

fn seen(comment: &Comment, level: Level, person: &str) -> bool {
    comment.author_id == person || comment.audience.is_none_or(|least| level as i32 >= least)
}

fn audience(wanted: Option<i32>, level: Level) -> Result<Option<i32>> {
    match wanted {
        None | Some(0 | 1) => Ok(None),
        Some(least @ (2 | 3)) if least <= level as i32 => Ok(Some(least)),
        Some(_) => Err(fail::invalid(
            "Choose a role that you have yourself.",
            "Bitte eine Rolle wählen, die du selbst hast.",
        )),
    }
}

pub fn list(issue: i64, level: Level) -> Result<Vec<CommentView>> {
    let mut found = Comment::query()
        .filter(Comment::ISSUE_ID.eq(issue))
        .order_by("id")
        .all()?;
    let person = access::person();
    found.retain(|comment| seen(comment, level, &person));
    let found = found.split_off(found.len().saturating_sub(COMMENT_LIMIT));
    let ids: Vec<i64> = found.iter().map(|comment| comment.id.get()).collect();
    let mut given = reactions::of(&ids)?;
    let names = Names::load(found.iter().map(|c| c.author_id.clone()))?;
    Ok(found
        .into_iter()
        .map(|c| CommentView {
            id: c.id.get(),
            author_name: names.get(&c.author_id),
            author_id: c.author_id,
            body: c.body.0,
            body_text: c.body_text,
            created_at: c.created_at,
            edited_at: c.edited_at,
            audience: c.audience,
            answers_id: c.answers_id,
            reactions: given.remove(&c.id.get()).unwrap_or_default(),
        })
        .collect())
}

pub fn copy(from: i64, to: i64) -> Result<()> {
    let loaded = load(from, Level::Viewer)?;
    let level = access::level(loaded.issue.project_id)?.ok_or_else(fail::not_found)?;
    let person = access::person();
    let held = Comment::query().filter(Comment::ISSUE_ID.eq(from));
    let mut made: HashMap<i64, i64> = HashMap::new();
    for comment in held.order_by("id").all()? {
        if !seen(&comment, level, &person) || made.len() >= COMMENT_LIMIT {
            continue;
        }
        let copied = Comment::insert(NewComment {
            issue_id: to,
            author_id: comment.author_id,
            body: comment.body,
            body_text: comment.body_text,
            created_at: comment.created_at,
            edited_at: comment.edited_at,
            audience: comment.audience,
            answers_id: comment
                .answers_id
                .and_then(|first| made.get(&first).copied()),
            imported: comment.imported,
        })?;
        made.insert(comment.id.get(), copied.id.get());
    }
    Ok(())
}

fn words(document: &Value) -> Result<String> {
    let text = rich::plain_text(document)?;
    if text.is_empty() {
        return Err(fail::invalid("Write something.", "Bitte etwas schreiben."));
    }
    Ok(text)
}

pub fn mentioned(project: i64, names: &[String]) -> Result<Vec<String>> {
    let mut found = Vec::new();
    for name in names {
        let wanted = rich::simplified(name);
        for text in [name.as_str(), rich::first_word(name), ""] {
            let people = members::people_who_may(project, text, Level::Viewer)?;
            let named = people
                .into_iter()
                .filter(|p| rich::simplified(&p.name) == wanted);
            let before = found.len();
            for person in named {
                names::met(&person.id, &person.name)?;
                found.push(person.id);
            }
            if found.len() > before {
                break;
            }
        }
    }
    Ok(found)
}

fn allowed(project: i64, people: Vec<String>, audience: Option<i32>) -> Result<Vec<String>> {
    let least = match audience {
        None => return Ok(people),
        Some(3) => Level::Admin,
        Some(_) => Level::Member,
    };
    let mut kept = Vec::new();
    for person in people {
        if access::may(project, &person, least)? {
            kept.push(person);
        }
    }
    Ok(kept)
}

fn announce(
    loaded: &Loaded,
    mentions: &[String],
    audience: Option<i32>,
    answered: Option<&Comment>,
) -> Result<()> {
    let Loaded { issue, project } = loaded;
    let mut watchers = watch::of(issue.id.get())?;
    if let Some(author) = answered.map(|comment| &comment.author_id)
        && !watchers.contains(author)
    {
        watchers.push(author.clone());
    }
    watchers.retain(|id| !mentions.contains(id));
    let watchers = allowed(project.id.get(), watchers, audience)?;
    let watchers = secrecy::only_who_see(issue, watchers)?;
    signals::notify(signals::Kind::Mentioned, issue, &project.key, mentions)?;
    signals::notify(signals::Kind::Commented, issue, &project.key, &watchers)?;
    for person in mentions.iter().chain([&access::person()]) {
        watch::add(issue.id.get(), person)?;
    }
    Ok(())
}

pub fn write(loaded: &Loaded, body: &Value, audience: Option<i32>) -> Result<i64> {
    written(loaded, body, audience, None)
}

fn written(
    loaded: &Loaded,
    body: &Value,
    audience: Option<i32>,
    answered: Option<&Comment>,
) -> Result<i64> {
    let text = words(body)?;
    let project = loaded.project.id.get();
    let mentions = allowed(project, mentioned(project, &rich::named(body)?)?, audience)?;
    let mentions = secrecy::only_who_see(&loaded.issue, mentions)?;
    let comment = Comment::insert(NewComment {
        issue_id: loaded.issue.id.get(),
        author_id: access::person(),
        body: Json(body.clone()),
        body_text: text,
        created_at: dates::now(),
        edited_at: None,
        audience,
        answers_id: answered.map(|first| first.answers_id.unwrap_or(first.id.get())),
        imported: false,
    })?;
    let mut issue = Issue::get(loaded.issue.id)?;
    issue.updated_at = dates::now();
    issue.update()?;
    announce(loaded, &mentions, audience, answered)?;
    signals::issue_changed(&issue, &loaded.project.key)?;
    rules::queue(&issue, "commented")?;
    Ok(comment.id.get())
}

pub fn add(issue: i64, body: &Value, wanted: Option<i32>) -> Result<()> {
    let (loaded, level) = held_by(issue, Right::Comment)?;
    archive::refuse(&loaded.issue)?;
    write(&loaded, body, audience(wanted, level)?)?;
    Ok(())
}

pub fn answer(id: i64, body: &Value, wanted: Option<i32>) -> Result<i64> {
    let (first, loaded, level) = own(id)?;
    let least = audience(wanted, level)?.max(first.audience);
    written(&loaded, body, least, Some(&first))?;
    Ok(loaded.issue.id.get())
}

pub fn readable(id: i64) -> Result<Loaded> {
    own(id).map(|(_, loaded, _)| loaded)
}

fn own(id: i64) -> Result<(Comment, Loaded, Level)> {
    let comment = Comment::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    let shown = load(comment.issue_id, Level::Viewer)?;
    let level = access::level(shown.issue.project_id)?.ok_or_else(fail::not_found)?;
    if !seen(&comment, level, &access::person()) {
        return Err(fail::not_found());
    }
    let (loaded, level) = held_by(comment.issue_id, Right::Comment)?;
    archive::refuse(&loaded.issue)?;
    Ok((comment, loaded, level))
}

pub fn edit(id: i64, body: &Value) -> Result<i64> {
    let (mut comment, loaded, _) = own(id)?;
    if comment.author_id != access::person() {
        return Err(fail::denied(
            "Only the author may edit a comment.",
            "Nur die verfassende Person darf den Kommentar ändern.",
        ));
    }
    comment.body_text = words(body)?;
    comment.body = Json(body.clone());
    comment.edited_at = Some(dates::now());
    comment.update()?;
    signals::issue_changed(&loaded.issue, &loaded.project.key)?;
    Ok(loaded.issue.id.get())
}

pub fn remove(id: i64) -> Result<()> {
    let (comment, loaded, level) = own(id)?;
    if comment.author_id != access::person() && level < Level::Admin {
        return Err(fail::denied(
            "Only the author or an administrator may delete a comment.",
            "Nur die verfassende Person oder ein Administrator darf den Kommentar löschen.",
        ));
    }
    let first = comment.id.get();
    let answers = Comment::query().filter(Comment::ANSWERS_ID.eq(Some(first)));
    for mut answer in answers.all()? {
        answer.answers_id = None;
        answer.update()?;
    }
    Comment::delete(comment.id)?;
    signals::issue_changed(&loaded.issue, &loaded.project.key)
}
