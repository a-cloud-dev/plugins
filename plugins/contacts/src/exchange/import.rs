use std::collections::BTreeSet;
use std::time::Duration;

use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use super::source::{self, AT_ONCE, MOST_PEOPLE, Piece, Surveyed};
use crate::books::{Book, Books};
use crate::budget::Budget;
use crate::change::{Plan, Step};
use crate::language::refuse;
use crate::store;
use crate::tables::{Import, NewImport};
use crate::vcard::{self, Node};

const MOST_FAILURES: usize = 50;
const AT_ONCE_BYTES: usize = 3 * 1024 * 1024;
const WORK_FOR: Duration = Duration::from_secs(6);
const CARDS_A_STEP: usize = 1_000;

#[acloud::data]
pub struct Report {
    pub id: Id,
    pub name: String,
    pub book: String,
    pub label: String,
    pub place: i64,
    pub total: i64,
    pub created: i64,
    pub skipped: i64,
    pub failed: Vec<String>,
    pub step: String,
    pub done: bool,
}

pub fn begin(books: &Books, blob: &Blob, book: &str, label: &str) -> Result<Id> {
    let book = books.writable(Some(book))?;
    if !label.trim().is_empty() {
        vcard::check_label(label)?;
    }
    let Surveyed { blob, cuts, count } = source::survey(blob)?;
    if count == 0 || count > MOST_PEOPLE {
        return Err(refuse(
            "A file can have 1 to 25,000 contacts",
            "Eine Datei darf 1 bis 25.000 Kontakte haben",
        ));
    }
    blob.keep()?;
    let made = Import::insert(NewImport {
        person: me()?.id,
        name: blob.name.clone(),
        blob: blob.id.clone(),
        collection: book.held.id.clone(),
        label: label.trim().to_owned(),
        cuts: Json(cuts),
        place: 0,
        total: i64::try_from(count)?,
        created: 0,
        skipped: 0,
        failed: Json(Vec::new()),
        step: Step::new("imported")?.id,
        done: false,
        made_at: Timestamp::now(),
    })?;
    Ok(made.id)
}

fn own(id: Id) -> Result<Import> {
    let found = Import::get(id)?;
    if found.person == me()?.id {
        Ok(found)
    } else {
        Err(Error::not_found())
    }
}

pub fn report(books: &Books, id: Id) -> Result<Report> {
    let found = own(id)?;
    let book = books.by_id(&found.collection);
    Ok(Report {
        id,
        name: found.name,
        book: book.map(|book| book.held.name.clone()).unwrap_or_default(),
        label: found.label,
        place: found.place,
        total: found.total,
        created: found.created,
        skipped: found.skipped,
        failed: found.failed.0,
        step: found.step,
        done: found.done,
    })
}

struct Portion {
    plan: Plan,
    count: i64,
    end: usize,
    bytes: usize,
    skipped: i64,
    failed: Vec<String>,
}

fn portion(piece: &Piece, book: &Book, state: &Import) -> Result<Portion> {
    let start = usize::try_from(state.place)?;
    let end = piece.end().min(start + AT_ONCE);
    let read: Vec<_> = (start..end)
        .map(|at| (at, piece.source.node(at - piece.first)))
        .collect();
    let uids: Vec<&str> = read
        .iter()
        .filter_map(|(_, one)| one.as_ref().ok().map(|(uid, _)| uid.as_str()))
        .collect();
    let known = store::etags(book.mirror, &uids)?;
    let mut out = Portion {
        plan: Plan::new(),
        count: 0,
        end: start,
        bytes: 0,
        skipped: 0,
        failed: Vec::new(),
    };
    let mut seen = BTreeSet::new();
    for (at, one) in read {
        if out.bytes > AT_ONCE_BYTES {
            break;
        }
        out.end = at + 1;
        match one {
            Err(reason) => out.failed.push(format!("{}:{reason}", at + 1)),
            Ok((uid, _)) if known.contains_key(&uid) || !seen.insert(uid.clone()) => {
                out.skipped += 1;
            }
            Ok((uid, node)) => {
                let data = labeled(node, &state.label)?.render();
                out.bytes += data.len();
                out.plan.add(book, &uid, data)?;
                out.count += 1;
            }
        }
    }
    Ok(out)
}

fn labeled(mut node: Node, label: &str) -> Result<Node> {
    if label.is_empty() {
        return Ok(node);
    }
    let mut labels = vcard::fields(&node).labels;
    if !labels.iter().any(|known| known == label) {
        labels.push(label.to_owned());
        vcard::label(&mut node, labels);
    }
    Ok(node)
}

fn apply(books: &Books, step: &Step, done: Portion, state: &mut Import) -> Result<()> {
    state.created += done.count;
    state.skipped += done.skipped;
    state.failed.0.extend(done.failed);
    state.failed.0.truncate(MOST_FAILURES);
    state.place = i64::try_from(done.end)?;
    done.plan.apply(books, step)
}

pub fn proceed(books: &Books, id: Id) -> Result<()> {
    let mut state = own(id)?;
    if state.done {
        return Ok(());
    }
    let book = books.writable(Some(&state.collection))?;
    let blob = blobs::get(&state.blob)?;
    let step = Step {
        id: state.step.clone(),
        action: "imported".to_owned(),
        person: state.person.clone(),
    };
    let cuts = state.cuts.0.clone();
    let total = usize::try_from(state.total)?;
    let read = |place: i64| source::piece(&blob, &cuts, total, usize::try_from(place)?);
    let mut piece = read(state.place)?;
    let mut budget = Budget::new(WORK_FOR, CARDS_A_STEP);
    while state.place < state.total && !budget.is_spent() {
        if usize::try_from(state.place)? >= piece.end() {
            state.place = i64::try_from(piece.until)?;
            if state.place < state.total {
                piece = read(state.place)?;
            }
            continue;
        }
        let next = portion(&piece, book, &state)?;
        budget.spend(AT_ONCE, next.bytes);
        apply(books, &step, next, &mut state)?;
        state = state.update()?;
        acloud::db::save()?;
    }
    if state.place >= state.total {
        blobs::release(&state.blob)?;
        state.done = true;
        state.update()?;
    }
    Ok(())
}

pub fn forget_old() -> Result<()> {
    let rows: Vec<(String, bool)> = acloud::db::statement(
        "DELETE FROM import WHERE made_at < now() - interval '2 days' RETURNING blob, done",
    )
    .rows()?;
    rows.iter()
        .filter(|(_, done)| !done)
        .try_for_each(|(blob, _)| blobs::release(blob))
}
