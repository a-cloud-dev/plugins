use acloud::prelude::*;
use acloud::webhooks;

use super::branch;
use crate::access::{self, Level};
use crate::tables::{CodeSource, NewCodeSource};
use crate::{dates, fail};

const KINDS: [&str; 2] = ["git", "gitlab"];

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct SourceView {
    pub kind: String,
    pub repository: String,
    pub opened_at: i64,
    pub heard_at: Option<i64>,
    pub creates: bool,
}

#[acloud::data]
pub struct CodePlace {
    pub kind: String,
    pub page: String,
    pub creates: bool,
}

#[acloud::data]
pub struct Opened {
    pub url: String,
    pub secret: String,
}

pub fn one(project: i64, kind: &str) -> Result<Option<CodeSource>> {
    CodeSource::query()
        .filter(CodeSource::PROJECT_ID.eq(project))
        .filter(CodeSource::KIND.eq(kind.to_owned()))
        .first()
}

fn all(project: i64) -> Result<Vec<CodeSource>> {
    CodeSource::query()
        .filter(CodeSource::PROJECT_ID.eq(project))
        .order_by("kind")
        .all()
}

pub fn list(project: i64) -> Result<Vec<SourceView>> {
    access::require(project, Level::Admin)?;
    let view = |source: CodeSource| {
        Ok(SourceView {
            creates: branch::is_possible(&source.kind, &source.page)?,
            kind: source.kind,
            repository: source.repository,
            opened_at: source.opened_at,
            heard_at: source.heard_at,
        })
    };
    all(project)?.into_iter().map(view).collect()
}

pub fn places(project: i64) -> Result<Vec<CodePlace>> {
    let place = |source: CodeSource| {
        Ok(CodePlace {
            creates: branch::is_possible(&source.kind, &source.page)?,
            kind: source.kind,
            page: source.page,
        })
    };
    all(project)?.into_iter().map(place).collect()
}

pub fn open(project: i64, kind: &str) -> Result<Opened> {
    access::require(project, Level::Admin)?;
    if !KINDS.contains(&kind) {
        return Err(fail::invalid("Unknown service.", "Unbekannter Dienst."));
    }
    let hook = webhooks::open(kind, project)?;
    let now = dates::now();
    match one(project, kind)? {
        Some(mut source) => {
            source.opened_at = now;
            source.heard_at = None;
            source.update()?;
        }
        None => {
            CodeSource::insert(NewCodeSource {
                project_id: project,
                kind: kind.to_owned(),
                repository: String::new(),
                page: String::new(),
                opened_at: now,
                heard_at: None,
            })?;
        }
    }
    Ok(Opened {
        url: hook.url,
        secret: hook.secret,
    })
}

pub fn heard(project: i64, kind: &str, repository: &str, page: &str) -> Result<()> {
    let Some(mut source) = one(project, kind)? else {
        return Ok(());
    };
    source.heard_at = Some(dates::now());
    if !repository.is_empty() {
        repository.clone_into(&mut source.repository);
    }
    if !page.is_empty() {
        page.clone_into(&mut source.page);
    }
    source.update().map(drop)
}

pub fn close(project: i64, kind: &str) -> Result<()> {
    access::require(project, Level::Admin)?;
    let source = one(project, kind)?.ok_or_else(fail::not_found)?;
    webhooks::close(&source.kind, project)?;
    CodeSource::delete(source.id)
}

pub fn close_all(project: i64) -> Result<()> {
    all(project)?
        .iter()
        .try_for_each(|source| webhooks::close(&source.kind, project))
}
