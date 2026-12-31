use std::collections::BTreeMap;

use acloud::pages::{Answer, show};
use acloud::prelude::*;

use crate::access::Access;
use crate::attachments::{self, AttachmentRow};
use crate::frame::{self, Frame};
use crate::names::Names;
use crate::part::{Part, Turn};
use crate::tables::Attachment;
use crate::views::with_files;

const ROWS: i64 = 50;

const HELD: &str = crate::visible!(
    ", hit AS MATERIALIZED (
         SELECT a.id, a.name, a.size, a.created_at, p.id AS page, p.title, p.emoji
         FROM attachment a JOIN wiki_page p ON p.id = a.page
         WHERE p.space = $5 AND p.state = 'current' AND p.published IS NOT NULL
           AND a.newest IS NULL AND a.deleted_at IS NULL
           AND strpos(lower(a.name), lower($6)) > 0
           AND CASE $7 WHEN 'picture' THEN a.media_type LIKE 'image/%'
                       WHEN 'media' THEN a.media_type LIKE 'video/%' OR a.media_type LIKE 'audio/%'
                       WHEN 'document' THEN a.media_type NOT LIKE 'image/%' AND a.media_type NOT LIKE 'video/%' AND a.media_type NOT LIKE 'audio/%'
                       ELSE TRUE END
           AND ",
    crate::may_see!(),
    ")
     SELECT h.id, h.page, h.title, h.emoji, (SELECT count(*) FROM hit), (SELECT coalesce(sum(size), 0)::bigint FROM hit)
     FROM hit h
     ORDER BY CASE WHEN $8 = 'size' THEN h.size END DESC NULLS LAST,
              CASE WHEN $8 = 'name' THEN lower(h.name) END COLLATE \"C\",
              h.created_at DESC, h.id DESC
     LIMIT $9 OFFSET $10"
);

#[data]
#[derive(Clone)]
pub struct FilesInput {
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub sort: String,
    #[serde(default)]
    pub page: String,
}

#[data]
pub struct HeldFile {
    pub file: AttachmentRow,
    pub page: Id,
    pub title: String,
    pub emoji: String,
}

#[acloud::view]
pub struct SpaceFiles {
    pub frame: Frame,
    pub filter: FilesInput,
    pub files: Vec<HeldFile>,
    pub count: i64,
    pub size: i64,
    pub part: Option<Part>,
}

type Row = (Id, Id, String, String, i64, i64);

fn rows(access: &Access, space: Id, asked: &FilesInput, turn: Turn) -> Result<Vec<Row>> {
    let name: String = asked.q.trim().chars().take(200).collect();
    access
        .ask(HELD)
        .bind(space)
        .bind(name)
        .bind(asked.kind.clone())
        .bind(asked.sort.clone())
        .bind(turn.size)
        .bind(turn.skip())
        .rows()
}

pub fn screen(access: &Access, key: &str, asked: FilesInput) -> Result<Answer> {
    let space = frame::by_key(access, key)?;
    let (rows, turn) =
        Turn::to(&asked.page, ROWS).read(|turn| rows(access, space.id, &asked, turn))?;
    let (count, size) = rows.first().map_or((0, 0), |row| (row.4, row.5));
    let part = turn.part(rows.len(), count);
    let held = Attachment::query()
        .filter(Attachment::ID.is_in(rows.iter().map(|row| row.0)))
        .all()?;
    let names = Names::of(held.iter().map(|one| &one.owner))?;
    let shown = attachments::rows(&held, &names).into_iter();
    let mut shown: BTreeMap<Id, AttachmentRow> = shown.map(|one| (one.id, one)).collect();
    let files = rows
        .into_iter()
        .filter_map(|(id, page, title, emoji, ..)| {
            shown.remove(&id).map(|file| HeldFile {
                file,
                page,
                title,
                emoji,
            })
        })
        .collect();
    let answer = show(&SpaceFiles {
        frame: Frame::in_space(access, &space)?,
        filter: asked,
        files,
        count,
        size,
        part,
    })?;
    with_files(answer, &held, true)
}
