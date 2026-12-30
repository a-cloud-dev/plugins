use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Held, Role};
use crate::entries;
use crate::entries::Item;
use crate::language::refuse;
use crate::notify;
use crate::people::Names;
use crate::tables::{NewRemark, Remark};

const MOST_LETTERS: usize = 5000;
const MOST_PUT: usize = 45_000;
const MOST_QUOTE: usize = 300;

#[data]
pub struct Said {
    pub id: Id,
    pub entry: Id,
    pub parent: Option<Id>,
    pub kind: String,
    pub author: String,
    pub name: String,
    pub body: String,
    pub put: String,
    pub quote: String,
    pub from: i32,
    pub to: i32,
    pub state: String,
    pub created_at: Timestamp,
    pub edited: bool,
}

#[data]
pub struct RemarkInput {
    #[serde(default)]
    pub entry: Option<Id>,
    #[serde(default)]
    pub people: Vec<String>,
    #[serde(default)]
    pub parent: Option<Id>,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub put: Option<String>,
    #[serde(default)]
    pub quote: String,
    #[serde(default)]
    pub from: i32,
    #[serde(default)]
    pub to: i32,
}

#[data]
pub struct StateInput {
    #[serde(default)]
    pub people: Vec<String>,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub put: Option<String>,
    #[serde(default)]
    pub quote: String,
    #[serde(default)]
    pub from: i32,
    #[serde(default)]
    pub to: i32,
}

pub fn list(project: Id) -> Result<Vec<Said>> {
    let found = Remark::query()
        .filter(Remark::PROJECT.eq(project))
        .filter(Remark::STATE.is_in(["open".to_owned(), "resolved".to_owned()]))
        .order_by(Remark::ID)
        .all()?;
    let names = Names::of(found.iter().map(|one| &one.author))?;
    let shown = found.into_iter().filter_map(|one| {
        let entry = one.entry?;
        Some(Said {
            id: one.id,
            entry,
            parent: one.parent,
            kind: one.kind,
            name: names.name(&one.author),
            author: one.author,
            body: one.body,
            put: one.put,
            quote: one.quote,
            from: one.from_at,
            to: one.to_at,
            state: one.state,
            created_at: one.created_at,
            edited: one.changed_at.is_some(),
        })
    });
    Ok(shown.collect())
}

pub fn park(project: Id, path: &str) -> Result<()> {
    statement(
        "UPDATE remark SET entry = NULL, gone_from = e.path FROM entry e
         WHERE remark.entry = e.id AND e.project = $1
           AND (e.path = $2 OR starts_with(e.path, $2 || '/'))",
    )
    .bind(project)
    .bind(path.to_owned())
    .execute()?;
    Ok(())
}

pub fn parked(project: Id) -> Result<Vec<String>> {
    let paths: Vec<(Option<String>,)> = statement(
        "SELECT DISTINCT gone_from FROM remark WHERE project = $1 AND gone_from IS NOT NULL",
    )
    .bind(project)
    .rows()?;
    Ok(paths.into_iter().filter_map(|(path,)| path).collect())
}

pub fn bring_back(entry: &Item) -> Result<()> {
    statement(
        "UPDATE remark SET entry = $1, gone_from = NULL WHERE project = $2 AND gone_from = $3",
    )
    .bind(entry.id)
    .bind(entry.project)
    .bind(entry.path.clone())
    .execute()?;
    Ok(())
}

fn told(project: Id) -> Result<()> {
    acloud::live::changed(Subject::new("project", project))
}

fn get(project: Id, id: Id) -> Result<Remark> {
    let found = Remark::query().filter(Remark::ID.eq(id)).first()?;
    found
        .filter(|one| one.project == project)
        .ok_or_else(Error::not_found)
}

fn fitting(put: String) -> Result<String> {
    let lines: Vec<&str> = put.split('\n').collect();
    if acloud::serde_json::to_vec(&lines)?.len() > MOST_PUT {
        return Err(refuse(
            "This change is too long. Suggest it in smaller parts",
            "Diese Änderung ist zu lang. Schlag sie in kleineren Teilen vor",
        ));
    }
    Ok(put)
}

fn rewrite(remark: &mut Remark, put: &str, input: &StateInput) -> Result<()> {
    if remark.kind != "change" || remark.state != "open" {
        return Err(refuse(
            "Somebody has already decided this",
            "Das hat schon jemand entschieden",
        ));
    }
    remark.put = fitting(put.to_owned())?;
    remark.quote = input.quote.chars().take(MOST_QUOTE).collect();
    remark.from_at = input.from.max(0);
    remark.to_at = input.to.max(remark.from_at);
    Ok(())
}

pub fn add(held: &Held, input: RemarkInput) -> Result<Id> {
    let project = held.project.id;
    let above = input.parent.map(|id| get(project, id)).transpose()?;
    let entry = match (&above, input.entry) {
        (Some(above), _) => above.entry.ok_or_else(Error::not_found)?,
        (None, Some(entry)) => entries::get(project, entry)?.id,
        (None, None) => return Err(Error::not_found()),
    };
    let is_change = above.is_none() && input.put.is_some();
    if !is_change && input.body.trim().is_empty() {
        return Err(refuse("Write something first", "Schreib zuerst etwas"));
    }
    let put = fitting(input.put.unwrap_or_default())?;
    let thread = above.as_ref().map(|above| above.parent.unwrap_or(above.id));
    let made = Remark::insert(NewRemark {
        project,
        entry: Some(entry),
        gone_from: None,
        parent: thread,
        kind: if is_change { "change" } else { "comment" }.to_owned(),
        author: held.me.clone(),
        body: input.body.trim().chars().take(MOST_LETTERS).collect(),
        put,
        quote: input.quote.chars().take(MOST_QUOTE).collect(),
        from_at: input.from.max(0),
        to_at: input.to.max(input.from).max(0),
        state: "open".to_owned(),
        closed_by: None,
        created_at: Timestamp::now(),
        changed_at: None,
    })?;
    notify::said(
        held,
        made.id,
        thread.unwrap_or(made.id),
        thread.is_some(),
        &input.people,
    )?;
    told(project)?;
    Ok(made.id)
}

pub fn change(held: &Held, id: Id, input: &StateInput) -> Result<()> {
    let project = held.project.id;
    let _: Vec<(Id,)> = statement("SELECT id FROM remark WHERE id = $1 FOR UPDATE")
        .bind(id)
        .rows()?;
    let mut remark = get(project, id)?;
    if let Some(body) = &input.body {
        if remark.author != held.me {
            return Err(Error::denied());
        }
        remark.body = body.trim().chars().take(MOST_LETTERS).collect();
        remark.changed_at = Some(Timestamp::now());
        let thread = remark.parent.unwrap_or(remark.id);
        notify::said(held, remark.id, thread, false, &input.people)?;
    }
    if let Some(put) = &input.put {
        if remark.author != held.me {
            return Err(Error::denied());
        }
        rewrite(&mut remark, put, input)?;
    }
    if let Some(state) = &input.state {
        let is_own = remark.author == held.me && state == "refused";
        let need = match state.as_str() {
            "open" | "resolved" if remark.kind == "comment" => Role::Comment,
            "open" if remark.author == held.me && remark.state == "refused" => Role::Comment,
            "open" => Role::Edit,
            "accepted" | "refused" if remark.kind == "change" => Role::Edit,
            _ => return Err(Error::not_found()),
        };
        if held.role < need && !is_own {
            return Err(Error::denied());
        }
        if remark.kind == "change" && remark.state != "open" && state != "open" {
            if remark.state == *state {
                return Ok(());
            }
            return Err(refuse(
                "Somebody has already decided this",
                "Das hat schon jemand entschieden",
            ));
        }
        remark.state.clone_from(state);
        remark.closed_by = (state != "open").then(|| held.me.clone());
    }
    remark.update()?;
    told(project)
}

pub fn agree(project: Id, decided: &BTreeMap<String, bool>) -> Result<()> {
    let mut changed = 0;
    for (id, is_in) in decided {
        let Ok(id) = id.parse::<Id>() else { continue };
        changed += statement(
            "UPDATE remark SET state = CASE WHEN $3 THEN 'accepted' ELSE 'open' END
             WHERE id = $1 AND project = $2 AND kind = 'change' AND (state = 'accepted') <> $3",
        )
        .bind(id)
        .bind(project)
        .bind(*is_in)
        .execute()?;
    }
    if changed > 0 { told(project) } else { Ok(()) }
}

pub fn delete(held: &Held, id: Id) -> Result<()> {
    let remark = get(held.project.id, id)?;
    if remark.author != held.me && held.role < Role::Owner {
        return Err(Error::denied());
    }
    Remark::delete(remark.id)?;
    told(held.project.id)
}
