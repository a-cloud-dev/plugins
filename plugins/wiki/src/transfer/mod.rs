mod archive;
mod entities;
mod front;
mod incoming;
mod large;
mod load;
mod locks;
mod olds;
mod outgoing;
mod pack;
mod paths;
mod reading;
mod remarks;
pub mod routes;
mod settle;
pub mod shown;
mod survey;
pub mod tables;
mod talking;
mod unpack;
mod written;

use std::time::Duration;

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::live;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access::{Access, Role};
use crate::jobs::{TransferWork, work};
use crate::language::refuse;
use crate::pages::{self, Place};
use crate::tables::{NewTransfer, NewTransferItem, Transfer, TransferItem};
pub use archive::{Archive, open as open_archive};
use load::Load;
pub use pack::Pack;
use pack::Piece;
pub use paths::{joined, last, media_type};
pub use settle::{Shown, alone, settle_with};
use survey::Found;
use unpack::Unpacked;

const SUBJECT: &str = "transfer";
const MOST_TRIES: i32 = 3;
const MOST_AT_ONCE: i64 = 3;
const MOST_PROBLEMS: usize = 200;
const KEPT: Duration = Duration::from_secs(24 * 3600);
const ROWS_AT_ONCE: usize = 100;

#[data]
#[derive(Clone, Default)]
pub struct ResultFile {
    pub blob: String,
    pub size: u64,
}

#[data]
#[derive(Clone, Default)]
pub struct Work {
    pub source: Option<String>,
    pub xml: Option<Unpacked>,
    pub facts: Option<String>,
    #[serde(default)]
    pub people: Option<String>,
    #[serde(default)]
    pub remarks: Option<String>,
    #[serde(default)]
    pub remarked: usize,
    pub parent: Option<Id>,
    pub page: Option<Id>,
    pub pieces: Vec<Piece>,
    pub joined: usize,
    #[serde(default)]
    pub load: Load,
    pub results: Vec<ResultFile>,
}

#[data]
#[derive(Clone)]
pub struct Problem {
    pub kind: String,
    pub title: String,
    pub detail: String,
    #[serde(default)]
    pub page: Option<Id>,
}

impl Problem {
    pub fn new(kind: &str, title: &str, detail: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            title: title.to_owned(),
            detail: detail.chars().take(200).collect(),
            page: None,
        }
    }

    pub fn on(self, page: Id) -> Self {
        Self {
            page: Some(page),
            ..self
        }
    }
}

impl Transfer {
    pub fn is_over(&self) -> bool {
        matches!(self.state.as_str(), "done" | "failed")
    }

    pub fn enter(&mut self, state: &str) {
        state.clone_into(&mut self.state);
    }

    pub fn fail(&mut self, why: &str) {
        self.enter("failed");
        self.problems.0.insert(0, Problem::new(why, "", ""));
    }

    pub fn note(&mut self, problem: Problem) {
        if self.problems.0.len() < MOST_PROBLEMS {
            self.problems.0.push(problem);
        }
    }

    fn release_scratch(&mut self) -> Result<()> {
        let work = &mut self.work.0;
        let mut blobs: Vec<String> = Vec::new();
        blobs.extend(work.source.take());
        blobs.extend(work.xml.take().into_iter().flat_map(|xml| xml.parts));
        blobs.extend(work.facts.take());
        blobs.extend(work.people.take());
        blobs.extend(work.remarks.take());
        blobs.extend(work.load.scratch());
        blobs.extend(work.pieces.drain(..).map(|piece| piece.blob));
        blobs.iter().try_for_each(|blob| blobs::release(blob))
    }
}

struct Wanted<'a> {
    space: Id,
    kind: &'a str,
    form: &'a str,
    title: String,
    state: &'a str,
    work: Work,
}

fn begin(access: &Access, wanted: Wanted) -> Result<Id> {
    let running: Option<(i64,)> = statement(
        "SELECT count(*) FROM transfer WHERE person = $1 AND state NOT IN ('done', 'failed')",
    )
    .bind(access.me().to_owned())
    .one()?;
    if running.is_some_and(|(count,)| count >= MOST_AT_ONCE) {
        return Err(refuse(
            "Three of your imports and exports are still running. Wait until one is done",
            "Drei deiner Importe und Exporte laufen noch. Warte, bis einer fertig ist",
        ));
    }
    let made = Transfer::insert(NewTransfer {
        space: wanted.space,
        person: access.me().to_owned(),
        name: access.actor.name.clone(),
        language: access.actor.language.clone().unwrap_or_default(),
        kind: wanted.kind.to_owned(),
        form: wanted.form.to_owned(),
        title: wanted.title,
        state: wanted.state.to_owned(),
        total: 0,
        done: 0,
        tries: 0,
        work: Json(wanted.work),
        problems: Json(Vec::new()),
        created_at: Timestamp::now(),
    })?;
    work::TRANSFER.enqueue(&TransferWork { transfer: made.id })?;
    Ok(made.id)
}

pub fn is_archive(file: &Blob) -> bool {
    file.name.to_lowercase().ends_with(".zip")
}

pub fn bring_in(access: &Access, space: Id, file: &Blob) -> Result<Id> {
    let place = Place {
        space,
        parent: None,
    };
    pages::require_place(access, place)?;
    file.keep()?;
    begin(
        access,
        Wanted {
            space,
            kind: "import",
            form: "",
            title: file.name.clone(),
            state: "reading",
            work: Work {
                source: Some(file.id.clone()),
                ..Work::default()
            },
        },
    )
}

pub fn send_out(access: &Access, space: Id, page: Option<Id>, form: &str) -> Result<Id> {
    if !["markdown", "html"].contains(&form) {
        return Err(Error::not_found());
    }
    let title = match page {
        Some(page) => access.page(page, Role::View)?.page.title,
        None => {
            access.require_space(space, Role::View)?;
            crate::tables::Space::get(space)?.name
        }
    };
    begin(
        access,
        Wanted {
            space,
            kind: "export",
            form,
            title,
            state: "gathering",
            work: Work {
                page,
                ..Work::default()
            },
        },
    )
}

pub fn insert_items(transfer: Id, found: &[Found], pages: &[Id], before: usize) -> Result<()> {
    for (part, some) in found.chunks(ROWS_AT_ONCE).enumerate() {
        let first = part * ROWS_AT_ONCE;
        let mut rows = Vec::with_capacity(some.len());
        for (at, one) in some.iter().enumerate() {
            rows.push(NewTransferItem {
                transfer,
                place: one.place.clone(),
                parent: one.parent.clone(),
                position: i32::try_from(before + first + at)?,
                title: one.title.chars().take(250).collect(),
                emoji: String::new(),
                source: one.source.clone(),
                more: Json(one.more.clone()),
                page: pages.get(first + at).copied(),
                is_done: false,
            });
        }
        TransferItem::insert_all(rows)?;
    }
    Ok(())
}

fn skip_broken(transfer: &mut Transfer) -> Result<bool> {
    if transfer.state == "talking" {
        transfer.note(Problem::new("remarks", &transfer.title.clone(), ""));
        transfer.enter("done");
        return Ok(true);
    }
    if transfer.work.0.load.give_up()? {
        return Ok(true);
    }
    if !matches!(transfer.state.as_str(), "filling" | "packing") {
        return Ok(false);
    }
    let broken: Option<(String,)> = statement(
        "UPDATE transfer_item SET is_done = true WHERE id = (
             SELECT id FROM transfer_item WHERE transfer = $1 AND NOT is_done ORDER BY position LIMIT 1)
         RETURNING title",
    )
    .bind(transfer.id)
    .one()?;
    let Some((title,)) = broken else {
        return Ok(false);
    };
    for blob in large::unfinished(&mut transfer.work.0.pieces) {
        blobs::release(&blob)?;
    }
    transfer.note(Problem::new("broken", &title, ""));
    transfer.done += 1;
    Ok(true)
}

pub fn step(id: Id) -> Result<()> {
    let Some(mut transfer) = Transfer::find(id)?.filter(|found| !found.is_over()) else {
        return Ok(());
    };
    transfer.tries += 1;
    if transfer.tries > MOST_TRIES {
        transfer.tries = 1;
        if !skip_broken(&mut transfer)? {
            transfer.fail("broken");
        }
    }
    let mut transfer = transfer.update()?;
    acloud::db::save()?;
    if !transfer.is_over() {
        let access = Access::in_space(
            (&transfer.person, &transfer.name),
            transfer.space,
            &guards_of(transfer.space)?,
        )?
        .speaking(&transfer.language);
        let need = if transfer.kind == "import" {
            Role::Edit
        } else {
            Role::View
        };
        let may = access.role_in(transfer.space) >= Some(need);
        match transfer.kind.as_str() {
            _ if !may => transfer.fail("rights"),
            "import" => incoming::step(&access, &mut transfer)?,
            _ => outgoing::step(&access, &mut transfer)?,
        }
        transfer.tries = 0;
    }
    if transfer.is_over() {
        transfer.release_scratch()?;
    } else {
        work::TRANSFER.enqueue(&TransferWork { transfer: id })?;
    }
    transfer.update()?;
    live::changed(Subject::new(SUBJECT, id))
}

fn guards_of(space: Id) -> Result<Vec<Id>> {
    let rows: Vec<(Id,)> = statement(
        "SELECT DISTINCT g.restriction FROM guard g JOIN wiki_page p ON p.id = g.page WHERE p.space = $1",
    )
    .bind(space)
    .rows()?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

fn forget(mut transfer: Transfer) -> Result<()> {
    transfer.release_scratch()?;
    for file in &transfer.work.0.results {
        blobs::release(&file.blob)?;
    }
    Transfer::delete(transfer.id)
}

pub fn forget_old() -> Result<()> {
    loop {
        let old = Transfer::query()
            .filter(Transfer::CREATED_AT.lt(Timestamp::now().minus(KEPT)))
            .first()?;
        let Some(old) = old else {
            return Ok(());
        };
        forget(old)?;
        acloud::db::save()?;
    }
}

pub fn forget_space(space: Id) -> Result<()> {
    let held = Transfer::query().filter(Transfer::SPACE.eq(space)).all()?;
    held.into_iter().try_for_each(forget)
}

pub fn forget_person(person: &str) -> Result<()> {
    let held = Transfer::query().filter(Transfer::PERSON.eq(person.to_owned()));
    held.all()?.into_iter().try_for_each(forget)
}

pub fn own(access: &Access, id: Id) -> Result<Transfer> {
    Transfer::find(id)?
        .filter(|found| found.person == access.me() && access.role_in(found.space).is_some())
        .ok_or_else(Error::not_found)
}

pub fn take_back(access: &Access, id: Id) -> Result<()> {
    let transfer = own(access, id)?;
    if transfer.kind != "import" || !transfer.is_over() {
        return Err(Error::not_found());
    }
    let tops: Vec<(Id,)> = statement(
        "SELECT p.id FROM transfer_item i JOIN wiki_page p ON p.id = i.page
         WHERE i.transfer = $1 AND i.parent IS NULL AND p.state = 'current' ORDER BY i.position",
    )
    .bind(id)
    .rows()?;
    for (page,) in tops {
        crate::removal::set_state(access, page, "trashed")?;
    }
    Ok(())
}

pub fn json_list(items: &[String]) -> Json<acloud::serde_json::Value> {
    Json(json!(items))
}
