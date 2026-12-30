use std::collections::BTreeSet;
use std::time::Duration;

use acloud::blobs::{self, Blob};
use acloud::db::statement;
use acloud::prelude::*;

use super::known::alike_before;
use super::look::{Sight, count, sight};
use super::source::{self, AT_ONCE, MOST_PEOPLE, Piece, Surveyed};
use crate::books::{Book, Books};
use crate::budget::Budget;
use crate::change::Plan;
use crate::journal::Step;
use crate::language::refuse;
use crate::merge;
use crate::shelf;
use crate::tables::{Import, NewImport};
use crate::vcard::{self, Fields, Node};

const MOST_FAILURES: usize = 50;
const AT_ONCE_BYTES: usize = 3 * 1024 * 1024;
const WORK_FOR: Duration = Duration::from_secs(6);
const CARDS_A_STEP: usize = 1_000;

#[acloud::data]
pub struct Report {
    pub id: Id,
    pub name: String,
    pub book: String,
    pub book_name: String,
    pub label: String,
    pub begun: bool,
    pub looked: i64,
    pub fresh: i64,
    pub same: i64,
    pub place: i64,
    pub total: i64,
    pub created: i64,
    pub skipped: i64,
    pub failed: Vec<String>,
    pub step: String,
    pub done: bool,
    pub undone: bool,
    pub alike: usize,
    pub sight: Option<Sight>,
}

#[acloud::data]
pub struct Way {
    #[serde(default)]
    pub book: String,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub without_alike: bool,
}

pub fn look(books: &Books, blob: &Blob) -> Result<Id> {
    let book = books.default()?;
    let Surveyed {
        blob,
        cuts,
        count: found,
    } = source::survey(blob)?;
    if found == 0 || found > MOST_PEOPLE {
        return Err(refuse(
            "A file can have 1 to 25,000 contacts",
            "Eine Datei darf 1 bis 25.000 Kontakte haben",
        ));
    }
    blob.keep()?;
    let mut made = Import::insert(NewImport {
        person: me()?.id,
        name: blob.name.clone(),
        blob: blob.id.clone(),
        collection: book.held.id.clone(),
        label: String::new(),
        without_alike: false,
        begun: false,
        looked: 0,
        fresh: 0,
        same: 0,
        cuts: Json(cuts),
        place: 0,
        total: i64::try_from(found)?,
        created: 0,
        skipped: 0,
        failed: Json(Vec::new()),
        step: Step::new("imported")?.id,
        done: false,
        made_at: Timestamp::now(),
    })?;
    count(books, book, &mut made)?;
    Ok(made.update()?.id)
}

fn own(id: Id) -> Result<Import> {
    let found = Import::get(id)?;
    if found.person == me()?.id {
        Ok(found)
    } else {
        Err(Error::not_found())
    }
}

pub fn begin(books: &Books, id: Id, way: &Way) -> Result<()> {
    let mut state = own(id)?;
    if state.begun {
        return Ok(());
    }
    let label = way.label.trim();
    if !label.is_empty() {
        vcard::check_label(label)?;
    }
    state
        .collection
        .clone_from(&books.writable(Some(&way.book))?.held.id);
    label.clone_into(&mut state.label);
    state.without_alike = way.without_alike;
    state.begun = true;
    state.update().map(drop)
}

pub fn forget(id: Id) -> Result<()> {
    let state = own(id)?;
    if state.begun {
        return Err(Error::invalid("this import has begun"));
    }
    blobs::release(&state.blob)?;
    Import::delete(id)
}

fn is_undone(step: &str) -> Result<bool> {
    let row: Option<(bool,)> =
        statement("SELECT coalesce(bool_and(undone), false) FROM change WHERE step = $1")
            .bind(step.to_owned())
            .one()?;
    Ok(row.is_some_and(|(undone,)| undone))
}

pub fn report(books: &Books, id: Id, page: usize) -> Result<Report> {
    let found = own(id)?;
    let book = books.by_id(&found.collection);
    let sight = match book {
        Ok(book) if !found.begun => Some(sight(books, book, &found, page)?),
        _ => None,
    };
    let undone = found.done && is_undone(&found.step)?;
    let is_new = found.done && !undone && found.created > 0;
    let alike = if is_new {
        merge::count_with(books, &found.person, &found.step)?
    } else {
        0
    };
    Ok(Report {
        id,
        name: found.name,
        book_name: book.map(|book| book.held.name.clone()).unwrap_or_default(),
        book: found.collection,
        begun: found.begun,
        looked: found.looked,
        fresh: found.fresh,
        same: found.same,
        label: found.label,
        place: found.place,
        total: found.total,
        created: found.created,
        skipped: found.skipped,
        failed: found.failed.0,
        step: found.step,
        done: found.done,
        undone,
        alike,
        sight,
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

fn portion(books: &Books, piece: &Piece, book: &Book, state: &Import) -> Result<Portion> {
    let start = usize::try_from(state.place)?;
    let end = piece.end().min(start + AT_ONCE);
    let read: Vec<Read> = (start..end)
        .map(|at| (at, piece.source.node(at - piece.first)))
        .collect();
    let uids: Vec<&str> = read
        .iter()
        .filter_map(|(_, one)| one.as_ref().ok().map(|(uid, _)| uid.as_str()))
        .collect();
    let known = shelf::ids(&book.held, &uids)?;
    let mut out = Portion {
        plan: Plan::new(),
        count: 0,
        end: start,
        bytes: 0,
        skipped: 0,
        failed: Vec::new(),
    };
    let mut seen = near(books, &read, state)?;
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
            Ok((_, node)) if vcard::is_private(&node) && !book.held.takes_private() => {
                out.failed.push(format!("{}:private", at + 1));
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

type Read = (usize, std::result::Result<(String, Node), &'static str>);

fn near(books: &Books, read: &[Read], state: &Import) -> Result<BTreeSet<String>> {
    if !state.without_alike {
        return Ok(BTreeSet::new());
    }
    let people = read.iter().filter_map(|(_, one)| one.as_ref().ok());
    let people: Vec<(&String, Fields)> = people
        .map(|(uid, node)| (uid, vcard::fields(node)))
        .collect();
    let fields: Vec<&Fields> = people.iter().map(|(_, fields)| fields).collect();
    let found = alike_before(books, &state.step, &fields)?
        .into_iter()
        .zip(&people);
    let near =
        found.filter_map(|(like, (uid, _))| like.filter(|one| one.is_same).map(|_| (*uid).clone()));
    Ok(near.collect())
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

fn apply(step: &Step, done: Portion, state: &mut Import) -> Result<()> {
    state.created += done.count;
    state.skipped += done.skipped;
    state.failed.0.extend(done.failed);
    state.failed.0.truncate(MOST_FAILURES);
    state.place = i64::try_from(done.end)?;
    done.plan.apply(step)
}

pub fn proceed(books: &Books, id: Id) -> Result<()> {
    let mut state = own(id)?;
    if state.done {
        return Ok(());
    }
    let book = books.writable(Some(&state.collection))?;
    if !state.begun {
        count(books, book, &mut state)?;
        return state.update().map(drop);
    }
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
        let next = portion(books, &piece, book, &state)?;
        budget.spend(AT_ONCE, next.bytes);
        apply(&step, next, &mut state)?;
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
