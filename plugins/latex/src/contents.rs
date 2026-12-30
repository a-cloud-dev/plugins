use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;
use md5::{Digest, Md5};

use crate::long::{self, Place};

pub fn digest(body: &str) -> String {
    let mut second = Md5::new();
    second.update("#");
    second.update(body);
    let both = [Md5::digest(body), second.finalize()];
    both.iter()
        .flatten()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn add(project: Id, body: &str) -> Result<Id> {
    let digest = digest(body);
    if let Some(id) = content_of(project, &digest)? {
        return Ok(id);
    }
    let mut first = body.to_owned();
    let rest = long::split(&mut first);
    let made: Option<(Id,)> = statement(
        "INSERT INTO content (project, digest, body) VALUES ($1, $2, $3)
         ON CONFLICT DO NOTHING RETURNING id",
    )
    .bind(project)
    .bind(digest.clone())
    .bind(first)
    .one()?;
    if let Some((id,)) = made {
        long::append(Place::Content, id, &rest)?;
        return Ok(id);
    }
    content_of(project, &digest)?.ok_or_else(Error::not_found)
}

fn content_of(project: Id, digest: &str) -> Result<Option<Id>> {
    let found: Option<(Id,)> =
        statement("SELECT id FROM content WHERE project = $1 AND digest = $2")
            .bind(project)
            .bind(digest.to_owned())
            .one()?;
    Ok(found.map(|(id,)| id))
}

pub fn digests(project: Id) -> Result<BTreeMap<Id, String>> {
    let rows: Vec<(Id, String)> = statement(
        "SELECT id, md5(body) || md5(concat('#', body))
         FROM entry WHERE project = $1 AND kind = 'text'",
    )
    .bind(project)
    .rows()?;
    Ok(rows.into_iter().collect())
}

pub fn of(project: Id) -> Result<BTreeMap<Id, (Id, String)>> {
    statement(
        "INSERT INTO content (project, digest, body)
         SELECT DISTINCT ON (digest) project, digest, body FROM (
             SELECT project, body, md5(body) || md5(concat('#', body)) AS digest
             FROM entry WHERE project = $1 AND kind = 'text'
         ) AS found
         ON CONFLICT DO NOTHING",
    )
    .bind(project)
    .execute()?;
    let rows: Vec<(Id, Id, String)> = statement(
        "SELECT e.id, c.id, c.digest FROM entry e JOIN content c
             ON c.project = e.project
             AND c.digest = md5(e.body) || md5(concat('#', e.body))
         WHERE e.project = $1 AND e.kind = 'text'",
    )
    .bind(project)
    .rows()?;
    let found = rows.into_iter();
    Ok(found
        .map(|(entry, content, digest)| (entry, (content, digest)))
        .collect())
}
