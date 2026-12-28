use acloud::blobs;
use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use super::{Problem, SUBJECT, own};
use crate::access::Access;
use crate::frame::Frame;
use crate::tables::{Space, Transfer};

const MOST_LISTED: usize = 10;
const PARTS: [&str; 7] = [
    "state", "total", "done", "problems", "files", "made", "form",
];

#[data]
pub struct TransferRow {
    pub id: Id,
    pub kind: String,
    pub form: String,
    pub title: String,
    pub state: String,
    pub created_at: Timestamp,
}

#[data]
pub struct TransferFile {
    pub key: String,
    pub name: String,
    pub size: i64,
}

#[data]
pub struct MadePage {
    pub id: Id,
    pub title: String,
}

#[acloud::view]
pub struct TransferView {
    pub frame: Frame,
    pub id: Id,
    pub kind: String,
    pub form: String,
    pub title: String,
    pub state: String,
    pub total: i32,
    pub done: i32,
    pub problems: Vec<Problem>,
    pub files: Vec<TransferFile>,
    pub made: Vec<MadePage>,
}

pub fn recent(access: &Access, space: Id) -> Result<Vec<TransferRow>> {
    let found = Transfer::query()
        .filter(Transfer::SPACE.eq(space))
        .filter(Transfer::PERSON.eq(access.me()))
        .order_by_desc(Transfer::ID)
        .all()?;
    let rows = found.into_iter().take(MOST_LISTED).map(|one| TransferRow {
        id: one.id,
        kind: one.kind,
        form: one.form,
        title: one.title,
        state: one.state,
        created_at: one.created_at,
    });
    Ok(rows.collect())
}

fn made(access: &Access, transfer: &Transfer) -> Result<Vec<MadePage>> {
    if transfer.kind != "import" || !transfer.is_over() {
        return Ok(Vec::new());
    }
    let rows: Vec<(Id, String)> = access
        .ask(crate::visible!(
            "SELECT p.id, p.title FROM transfer_item i JOIN wiki_page p ON p.id = i.page
             WHERE i.transfer = $5 AND i.parent IS NULL AND p.state = 'current' AND ",
            crate::may_see!(),
            " ORDER BY i.position LIMIT 20"
        ))
        .bind(transfer.id)
        .rows()?;
    let pages = rows.into_iter().map(|(id, title)| MadePage { id, title });
    Ok(pages.collect())
}

pub fn view(access: &Access, id: Id) -> Result<Answer> {
    let transfer = own(access, id)?;
    let space = Space::get(transfer.space)?;
    let mut files = Vec::new();
    let mut held = Vec::new();
    for (at, result) in transfer.work.0.results.iter().enumerate() {
        let blob = blobs::get(&result.blob)?;
        files.push(TransferFile {
            key: format!("file{at}"),
            name: blob.name.clone(),
            size: i64::try_from(result.size)?,
        });
        held.push(blob);
    }
    let made = made(access, &transfer)?;
    let mut answer = show(&TransferView {
        frame: Frame::in_space(access, &space)?,
        id,
        kind: transfer.kind,
        form: transfer.form,
        title: transfer.title,
        state: transfer.state,
        total: transfer.total,
        done: transfer.done,
        problems: transfer.problems.0,
        files,
        made,
    })?;
    for (at, blob) in held.iter().enumerate() {
        answer = answer.file(&format!("file{at}"), blob, Presentation::Download);
    }
    let answer = answer.watch(Subject::new(SUBJECT, id), &PARTS);
    Ok(crate::live::with_tree(answer, space.id))
}
