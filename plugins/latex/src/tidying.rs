use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;

use crate::work::{ProjectWork, jobs};

const AT_ONCE: i64 = 200;

pub fn keep(blob: &Blob) -> Result<()> {
    statement("INSERT INTO stored (blob) VALUES ($1) ON CONFLICT DO NOTHING")
        .bind(blob.id.clone())
        .execute()?;
    blob.keep()
}

pub fn soon() -> Result<()> {
    jobs::RELEASE_FILES.key("all").enqueue(&())
}

pub fn ask_all() -> Result<()> {
    let projects: Vec<(Id,)> = statement(
        "SELECT id FROM project p WHERE EXISTS (
             SELECT 1 FROM version v WHERE v.project = p.id AND v.made_at > $1)
         ORDER BY id",
    )
    .bind(Timestamp::now().minus(std::time::Duration::from_secs(40 * 86_400)))
    .rows()?;
    for (project,) in projects {
        jobs::TIDY_PROJECT
            .key(project.to_string())
            .enqueue(&ProjectWork { project })?;
    }
    soon()
}

pub fn thin(project: Id) -> Result<()> {
    let is_there: Option<(Id,)> = statement("SELECT id FROM project WHERE id = $1 FOR UPDATE")
        .bind(project)
        .one()?;
    if is_there.is_none() {
        return Ok(());
    }
    statement(
        "DELETE FROM version WHERE id IN (
             SELECT id FROM (
                 SELECT id, label, reason, row_number() OVER (
                     PARTITION BY CASE
                         WHEN made_at > now() - interval '1 day' THEN 'all' || id
                         WHEN made_at > now() - interval '30 days' THEN 'hour' || date_trunc('hour', made_at)
                         ELSE 'day' || date_trunc('day', made_at)
                     END ORDER BY number DESC) AS place
                 FROM version WHERE project = $1) AS held
             WHERE place > 1 AND label = '' AND reason = '')",
    )
    .bind(project)
    .execute()?;
    statement(
        "DELETE FROM content WHERE project = $1 AND id NOT IN (
             SELECT (one ->> 'content')::bigint FROM version, jsonb_array_elements(kept) AS one
             WHERE project = $1 AND one ->> 'content' IS NOT NULL
             UNION SELECT content FROM mirrored WHERE project = $1 AND content IS NOT NULL)",
    )
    .bind(project)
    .execute()?;
    Ok(())
}

pub fn release() -> Result<()> {
    let unused: Vec<(Id, String)> = statement(
        "DELETE FROM stored WHERE id IN (
             SELECT id FROM stored WHERE blob NOT IN (
                 SELECT blob FROM entry WHERE blob IS NOT NULL
                 UNION SELECT one ->> 'blob' FROM version, jsonb_array_elements(kept) AS one
                 WHERE one ->> 'blob' IS NOT NULL)
             ORDER BY id LIMIT $1)
         RETURNING id, blob",
    )
    .bind(AT_ONCE)
    .rows()?;
    for (_, blob) in &unused {
        acloud::blobs::release(blob)?;
    }
    if i64::try_from(unused.len())? == AT_ONCE {
        soon()?;
    }
    Ok(())
}
