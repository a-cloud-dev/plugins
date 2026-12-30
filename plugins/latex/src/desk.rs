use std::time::Duration;

use acloud::pages::{Answer, Presentation, show, wants};
use acloud::prelude::*;

use crate::access::{Held, Role};
use crate::asked::At;
use crate::views::Desk;
use crate::{changes, doi, drive, entries, links, people, remarks, shelf};

const JUST_MADE: Duration = Duration::from_secs(10 * 60);

fn has_just_made(held: &Held) -> bool {
    let since = Timestamp::now().minus(JUST_MADE);
    held.project.owner == held.me && held.project.created_at >= since
}

pub fn shown(held: Held, asked: At) -> Result<Answer> {
    let id = held.project.id;
    let is_new = has_just_made(&held);
    let mut entries = entries::list(id)?;
    let mut linked = Vec::new();
    links::show(&mut entries, |key, file| {
        linked.push((key.to_owned(), file.to_owned()));
    })?;
    let blobs: Vec<String> = entries
        .iter()
        .filter(|entry| entry.kind == "file")
        .filter_map(|entry| entry.blob.clone())
        .collect();
    let is_asked = held.role == Role::Owner && wants("sharing");
    let sharing = is_asked.then(|| people::sharing(&held)).transpose()?;
    let kept_pdf = drive::kept(&held)?;
    let past = asked.past.map(|version| changes::blobs_in(id, version));
    let past = past.transpose()?.unwrap_or_default();
    let mut answer = show(&Desk {
        id,
        sharing,
        entries,
        remarks: remarks::list(id)?,
        role: held.role,
        me: held.me,
        trashed: held.project.trashed_at.is_some(),
        title: held.project.title,
        main: held.project.main,
        program: held.project.program,
        language: held.project.language,
        saved: held.project.saved,
        left_out: asked.left,
        shares: asked.shares && held.role == Role::Owner,
        unpack: asked.unpack.filter(|_| is_new),
        fetches: asked.fetches && is_new,
        has_doi: doi::is_on()?,
        has_code: held.role >= Role::Edit && doi::has_code()?,
        has_zotero: held.role >= Role::Edit && doi::has_zotero()?,
        is_template: held.project.is_template == Some(true),
        file: asked.file,
        remark: asked.remark,
        kept_pdf,
        is_rich: shelf::is_rich()?,
        only_pages: asked.pages,
        past: past.clone(),
    })?;
    let old = past.into_iter().filter(|blob| !blobs.contains(blob));
    for blob in old.chain(blobs.iter().cloned()) {
        answer = answer.kept_file(&blob, &blob, Presentation::Inline);
    }
    answer = links::with(answer, &linked);
    Ok(answer.watch(Subject::new("project", id), &[]))
}
