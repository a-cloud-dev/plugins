use std::collections::BTreeSet;
use std::time::Duration;

use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use sha2::{Digest, Sha256};

use super::{decode, table};
use crate::books::{Book, Books};
use crate::change::{Plan, Step};
use crate::language::refuse;
use crate::store;
use crate::tables::{Import, NewImport};
use crate::vcard::{self, Fields, Node};

const MOST_BYTES: u64 = 25 * 1024 * 1024;
const MOST_PEOPLE: usize = 25_000;
const MOST_FAILURES: usize = 50;
const AT_ONCE: usize = 100;
const AT_ONCE_BYTES: usize = 3 * 1024 * 1024;
const WORK_FOR: Duration = Duration::from_secs(6);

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

enum Source {
    Cards(Vec<String>),
    Table(table::Rows),
}

fn cards(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        let word = line.trim();
        if word.eq_ignore_ascii_case("BEGIN:VCARD") {
            current = Some(String::new());
        }
        if let Some(card) = current.as_mut() {
            card.push_str(line.trim_end_matches('\r'));
            card.push_str("\r\n");
        }
        if word.eq_ignore_ascii_case("END:VCARD") {
            found.extend(current.take());
        }
    }
    found
}

fn source(text: &str) -> Result<Source> {
    let head: String = text.chars().take(2000).collect();
    let is_cards = head.to_ascii_uppercase().contains("BEGIN:VCARD");
    if is_cards {
        return Ok(Source::Cards(cards(text)));
    }
    table::read(text, MOST_PEOPLE + 1)
        .map(Source::Table)
        .ok_or_else(|| {
            refuse(
                "This is neither a vCard file nor a table with names, addresses or numbers",
                "Das ist weder eine vCard-Datei noch eine Tabelle mit Namen, Adressen oder Nummern",
            )
        })
}

impl Source {
    fn len(&self) -> usize {
        match self {
            Self::Cards(all) => all.len(),
            Self::Table(all) => all.rows.len(),
        }
    }

    fn node(&self, at: usize) -> std::result::Result<(String, Node), &'static str> {
        match self {
            Self::Cards(all) => card(&all[at]),
            Self::Table(all) => row(&table::person(&all.columns, &all.rows[at])),
        }
    }
}

fn mark(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let digits = digest.iter().take(16).map(|byte| format!("{byte:02x}"));
    format!("import-{}", digits.collect::<String>())
}

fn card(text: &str) -> std::result::Result<(String, Node), &'static str> {
    let mut node = vcard::parse(text).map_err(|_| "unreadable")?;
    if !crate::record::is_person(&node) {
        return Err("group");
    }
    vcard::complete(&mut node).map_err(|_| "nameless")?;
    let given = vcard::first_text(&node, "UID");
    let is_usable = !given.trim().is_empty() && given.len() <= 200;
    let uid = if is_usable { given } else { mark(text) };
    if !is_usable {
        vcard::set_uid(&mut node, &uid);
    }
    Ok((uid, node))
}

fn row(fields: &Fields) -> std::result::Result<(String, Node), &'static str> {
    if *fields == Fields::default() {
        return Err("empty");
    }
    let uid = mark(&acloud::serde_json::to_string(fields).unwrap_or_default());
    let node = vcard::new_card(&uid, fields.clone(), Timestamp::now()).map_err(|error| {
        if error.message().contains("name") {
            "nameless"
        } else {
            "invalid"
        }
    })?;
    Ok((uid, node))
}

fn text_of(blob: &Blob) -> Result<String> {
    if blob.size > MOST_BYTES {
        return Err(refuse(
            "The file can have at most 25 MB",
            "Die Datei darf höchstens 25 MB haben",
        ));
    }
    Ok(decode::text(blob.bytes()?))
}

pub fn begin(books: &Books, blob: &Blob, book: &str, label: &str) -> Result<Id> {
    let book = books.writable(Some(book))?;
    if !label.trim().is_empty() {
        vcard::check_label(label)?;
    }
    let count = source(&text_of(blob)?)?.len();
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
    skipped: i64,
    failed: Vec<String>,
}

fn portion(source: &Source, book: &Book, state: &Import) -> Result<Portion> {
    let start = usize::try_from(state.place)?;
    let end = source.len().min(start + AT_ONCE);
    let read: Vec<_> = (start..end).map(|at| (at, source.node(at))).collect();
    let uids: Vec<&str> = read
        .iter()
        .filter_map(|(_, one)| one.as_ref().ok().map(|(uid, _)| uid.as_str()))
        .collect();
    let known = store::etags(book.mirror, &uids)?;
    let mut out = Portion {
        plan: Plan::new(),
        count: 0,
        end: start,
        skipped: 0,
        failed: Vec::new(),
    };
    let (mut seen, mut bytes) = (BTreeSet::new(), 0);
    for (at, one) in read {
        if bytes > AT_ONCE_BYTES {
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
                bytes += data.len();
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
    let source = source(&text_of(&blobs::get(&state.blob)?)?)?;
    let step = Step {
        id: state.step.clone(),
        action: "imported".to_owned(),
        person: state.person.clone(),
    };
    let until = Timestamp::now().plus(WORK_FOR);
    while state.place < state.total && Timestamp::now() < until {
        let next = portion(&source, book, &state)?;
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
