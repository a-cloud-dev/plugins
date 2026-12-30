mod compare;
mod hosts;
mod looking;
mod news;
mod packing;
mod plan;
mod pointing;
mod pull;
mod push;
mod repository;
mod tree;

use std::collections::BTreeMap;

use acloud::db::{self, statement};
use acloud::prelude::*;

use crate::access::{Held, Role, current};
use crate::effort::Effort;
use crate::entries::{self, Item};
use crate::history;
use crate::incoming::Brought;
use crate::language::refuse;
use crate::projects::{self, Came};
use crate::tables::{Mirror, NewMirror};
use crate::{contents, doi, paths};
use compare::{Base, Bases};
use hosts::{Host, Kind};
pub use looking::inside;
use news::{Asked, News};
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
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Changed {
    pub path: String,
    pub what: String,
    pub mark: String,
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
    pub alone: bool,
    #[serde(default)]
    pub skip: Vec<String>,
    #[serde(default)]
    pub choices: Choices,
    #[serde(default)]
    pub anyway: bool,
}

#[data]
pub struct PushInput {
    #[serde(default)]
    pub message: String,
    pub page: String,
    pub branch: String,
    pub files: Vec<Changed>,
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

fn still(before: &Mirror) -> Result<()> {
    history::hold(before.project)?;
    let state = |one: &Mirror| (one.page.clone(), one.branch.clone(), one.head.clone());
    if mirror(before.project)?.is_some_and(|now| state(&now) == state(before)) {
        return Ok(());
    }
    Err(refuse(
        "Somebody fetched, sent or changed the connection at the same moment. Fetch the changes again",
        "Im selben Moment hat jemand geholt, gesendet oder die Verbindung geändert. Hol die Änderungen noch einmal",
    ))
}

fn locals(project: Id) -> Result<Locals> {
    let mut found = Locals::new();
    let mut digests = contents::digests(project)?;
    for item in entries::of(project)? {
        if item.kind != "folder" && paths::is_leaving(&item.path) {
            continue;
        }
        let mark = match (item.kind.as_str(), &item.blob) {
            ("text", _) => digests.remove(&item.id).unwrap_or_default(),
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
    let one = |path: &str, what: &str, mark: &str| Changed {
        path: path.to_owned(),
        what: what.to_owned(),
        mark: mark.to_owned(),
    };
    let here = locals.iter().filter_map(|(path, local)| {
        if !["text", "file"].contains(&local.item.kind.as_str()) {
            return None;
        }
        match bases.get(path) {
            None => Some(one(path, "new", &local.mark)),
            Some(base) if base.ours != local.mark => Some(one(path, "changed", &local.mark)),
            Some(_) => None,
        }
    });
    let gone = bases
        .iter()
        .filter(|(path, _)| !locals.contains_key(*path) && !paths::is_leaving(path));
    here.chain(gone.map(|(path, base)| one(path, "gone", &base.theirs)))
        .collect()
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
    let mut host = Host::at(&wanted.page, None)?;
    let asked = |host: &Host| {
        let branch = branch_of(host, &wanted.branch)?;
        let head = host.head(&branch)?;
        Ok((branch, head))
    };
    let (branch, head) = match wanted.key.trim() {
        "" => asked(&host)?,
        key => host.trying(key, asked)?,
    };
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
    let (host, branch, head) = found(wanted)?;
    host.tree(&head)?;
    link(held.project.id, &host, branch)
}

pub fn write_key(held: &Held, key: &str) -> Result<()> {
    let (_, mut host) = linked(held.project.id)?;
    db::save()?;
    match key.trim() {
        "" => host.drop_key(),
        key => host.trying(key, |host| host.default_branch().map(drop)),
    }
}

pub fn begin(wanted: &Wanted) -> Result<Came> {
    let (host, branch, head) = found(wanted)?;
    let asked = Asked {
        head: &head,
        bases: &Bases::new(),
        is_alone: false,
        skip: &[],
    };
    let news = News::fetch(&host, &asked, Effort::whole())?;
    let title = host.page.rsplit('/').next().unwrap_or("LaTeX").to_owned();
    let nothing = Brought {
        files: Vec::new(),
        main: String::new(),
        program: "pdftex".to_owned(),
        left_out: 0,
        waits: false,
    };
    let project = projects::make(&title, nothing)?;
    link(project.id, &host, branch)?;
    let held = current(project.id, Role::Owner)?;
    let (mirror, _) = linked(project.id)?;
    let done = pull::apply(&held, &mirror, &news, &BTreeMap::new(), true)?;
    news.done()?;
    Ok(Came {
        left_out: done.left_out,
        fetches: done.more || !done.too_large.is_empty(),
        ..Came::whole(project)
    })
}

#[cfg(test)]
mod tests {
    use acloud::testing::TestApp;

    use super::*;
    use crate::projects;

    fn moved_on(text: &'static str) -> bool {
        let mut app = TestApp::start(env!("CARGO_MANIFEST_DIR")).expect("the test app starts");
        app.sign_in("1", "Ada Berg");
        let refused = app.run(|| {
            let project = projects::from_template("Harbour", "blank")?.id;
            Mirror::insert(NewMirror {
                project,
                kind: "github".to_owned(),
                page: "https://github.com/harbour/thesis".to_owned(),
                branch: "main".to_owned(),
                head: "a".to_owned(),
                at: None,
            })?;
            let before = mirror(project)?.ok_or_else(Error::not_found)?;
            still(&before)?;
            statement(text).bind(project).execute()?;
            Ok(still(&before).is_err())
        });
        refused.expect("it runs")
    }

    #[test]
    fn who_was_overtaken_changes_nothing() {
        for text in [
            "UPDATE mirror SET head = 'b' WHERE project = $1",
            "UPDATE mirror SET branch = 'b' WHERE project = $1",
            "UPDATE mirror SET page = 'b' WHERE project = $1",
            "DELETE FROM mirror WHERE project = $1",
        ] {
            assert!(moved_on(text), "{text}");
        }
        assert!(!moved_on("UPDATE mirror SET at = NULL WHERE project = $1"));
    }
}
