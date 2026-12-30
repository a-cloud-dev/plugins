mod compare;
mod hosts;
mod pull;
mod push;
mod repository;

use std::collections::BTreeMap;

use acloud::db::{self, statement};
use acloud::prelude::*;

use crate::access::{Held, Role, current};
use crate::entries::{self, Item};
use crate::history::digest;
use crate::incoming::{self, Brought};
use crate::language::refuse;
use crate::tables::{Mirror, NewMirror, Project};
use crate::{doi, paths, projects};
use compare::{Base, Bases};
use hosts::{Host, Kind};
use pull::Choices;
pub use pull::pull;
pub use push::push;

const MOST_BRANCH: usize = 200;

#[data]
pub struct Repository {
    pub page: String,
    pub server: String,
    pub branch: String,
    pub at: Option<Timestamp>,
    pub has_key: bool,
    pub is_fetched: bool,
    pub changed: Vec<Changed>,
}

#[data]
pub struct Changed {
    pub path: String,
    pub what: String,
}

#[data]
pub struct Wanted {
    pub page: String,
    #[serde(default)]
    pub branch: String,
    #[serde(default)]
    pub key: String,
}

#[data]
pub struct KeyInput {
    pub key: String,
}

#[data]
pub struct PullInput {
    #[serde(default)]
    pub head: Option<String>,
    #[serde(default)]
    pub choices: Choices,
    #[serde(default)]
    pub anyway: bool,
}

#[data]
pub struct PushInput {
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub anyway: bool,
}

pub struct Local {
    pub item: Item,
    pub mark: String,
}

type Locals = BTreeMap<String, Local>;

pub fn allowed() -> Result<()> {
    if doi::has_code()? {
        return Ok(());
    }
    Err(refuse(
        "The administrator has not allowed this",
        "Das ist von der Verwaltung nicht erlaubt",
    ))
}

fn mirror(project: Id) -> Result<Option<Mirror>> {
    Mirror::query().filter(Mirror::PROJECT.eq(project)).first()
}

fn linked(project: Id) -> Result<(Mirror, Host)> {
    allowed()?;
    let mirror = mirror(project)?.ok_or_else(|| {
        refuse(
            "This project is not connected with a repository",
            "Dieses Projekt ist mit keinem Repository verbunden",
        )
    })?;
    let host = Host::at(&mirror.page, Some(Kind::of(&mirror.kind)))?;
    Ok((mirror, host))
}

fn locals(project: Id) -> Result<Locals> {
    let mut found = Locals::new();
    for item in entries::of(project)? {
        if item.kind != "folder" && paths::is_leaving(&item.path) {
            continue;
        }
        let mark = match (item.kind.as_str(), &item.blob) {
            ("text", _) => digest(&item.body()?),
            (_, Some(blob)) => blob.clone(),
            _ => String::new(),
        };
        found.insert(item.path.clone(), Local { item, mark });
    }
    Ok(found)
}

fn bases(project: Id) -> Result<Bases> {
    let rows: Vec<(String, String, String, Option<Id>)> =
        statement("SELECT path, theirs, ours, content FROM mirrored WHERE project = $1")
            .bind(project)
            .rows()?;
    let base = |(path, theirs, ours, content)| {
        (
            path,
            Base {
                theirs,
                ours,
                content,
            },
        )
    };
    Ok(rows.into_iter().map(base).collect())
}

fn remember(project: Id, path: &str, base: Base) -> Result<()> {
    statement(
        "INSERT INTO mirrored (project, path, theirs, ours, content) VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (tenant, project, path)
         DO UPDATE SET theirs = excluded.theirs, ours = excluded.ours, content = excluded.content",
    )
    .bind(project)
    .bind(path.to_owned())
    .bind(base.theirs)
    .bind(base.ours)
    .bind(base.content)
    .execute()
    .map(drop)
}

fn forget(project: Id, path: &str) -> Result<()> {
    statement("DELETE FROM mirrored WHERE project = $1 AND path = $2")
        .bind(project)
        .bind(path.to_owned())
        .execute()
        .map(drop)
}

fn reached(project: Id, head: &str) -> Result<()> {
    statement("UPDATE mirror SET head = $2, at = $3 WHERE project = $1")
        .bind(project)
        .bind(head.to_owned())
        .bind(Timestamp::now())
        .execute()?;
    acloud::live::changed(Subject::new("project", project))
}

fn changed(locals: &Locals, bases: &Bases) -> Vec<Changed> {
    let one = |path: &str, what: &str| Changed {
        path: path.to_owned(),
        what: what.to_owned(),
    };
    let here = locals.iter().filter_map(|(path, local)| {
        if !["text", "file"].contains(&local.item.kind.as_str()) {
            return None;
        }
        match bases.get(path) {
            None => Some(one(path, "new")),
            Some(base) if base.ours != local.mark => Some(one(path, "changed")),
            Some(_) => None,
        }
    });
    let gone = bases.keys().filter(|path| !locals.contains_key(*path));
    here.chain(gone.map(|path| one(path, "gone"))).collect()
}

pub fn shown(held: &Held) -> Result<Option<Repository>> {
    let project = held.project.id;
    allowed()?;
    if mirror(project)?.is_none() {
        return Ok(None);
    }
    let (mirror, host) = linked(project)?;
    Ok(Some(Repository {
        server: host.server().to_owned(),
        has_key: host.has_key()?,
        page: mirror.page,
        branch: mirror.branch,
        at: mirror.at,
        is_fetched: !mirror.head.is_empty(),
        changed: changed(&locals(project)?, &bases(project)?),
    }))
}

fn branch_of(host: &Host, wanted: &str) -> Result<String> {
    let wanted = wanted.trim();
    if wanted.len() > MOST_BRANCH || wanted.chars().any(char::is_control) {
        return Err(hosts::absent());
    }
    match wanted {
        "" => host.default_branch(),
        wanted => Ok(wanted.to_owned()),
    }
}

fn found(wanted: &Wanted) -> Result<(Host, String, String)> {
    allowed()?;
    db::save()?;
    let host = Host::at(&wanted.page, None)?;
    let has_new = !wanted.key.trim().is_empty();
    if has_new {
        host.set_key(&wanted.key)?;
        db::save()?;
    }
    let asked = branch_of(&host, &wanted.branch)
        .and_then(|branch| host.head(&branch).map(|head| (branch, head)));
    if asked.is_err() && has_new {
        host.drop_key()?;
        db::save()?;
    }
    let (branch, head) = asked?;
    Ok((host, branch, head))
}

fn link(project: Id, host: &Host, branch: String) -> Result<()> {
    unlink(project)?;
    Mirror::insert(NewMirror {
        project,
        kind: host.kind.name().to_owned(),
        page: host.page.clone(),
        branch,
        head: String::new(),
        at: None,
    })?;
    acloud::live::changed(Subject::new("project", project))
}

pub fn unlink(project: Id) -> Result<()> {
    for text in [
        "DELETE FROM mirrored WHERE project = $1",
        "DELETE FROM mirror WHERE project = $1",
    ] {
        statement(text).bind(project).execute()?;
    }
    acloud::live::changed(Subject::new("project", project))
}

pub fn connect(held: &Held, wanted: &Wanted) -> Result<()> {
    let (host, branch, _) = found(wanted)?;
    link(held.project.id, &host, branch)
}

pub fn write_key(held: &Held, key: &str) -> Result<()> {
    let (_, host) = linked(held.project.id)?;
    match key.trim().is_empty() {
        true => host.drop_key(),
        false => host.set_key(key),
    }
}

pub fn begin(wanted: &Wanted) -> Result<(Project, usize)> {
    let (host, branch, head) = found(wanted)?;
    let packed = host.files(&head)?;
    let used = packed.id.clone();
    let zip = incoming::open(packed)?;
    let title = host.page.rsplit('/').next().unwrap_or("LaTeX").to_owned();
    let nothing = Brought {
        files: Vec::new(),
        main: String::new(),
        program: "pdftex".to_owned(),
        left_out: 0,
    };
    let project = projects::make(&title, nothing)?;
    link(project.id, &host, branch)?;
    let held = current(project.id, Role::Owner)?;
    let done = pull::apply(&held, &zip, &head, &BTreeMap::new(), true)?;
    acloud::blobs::release(&used)?;
    Ok((project, done.left_out))
}
