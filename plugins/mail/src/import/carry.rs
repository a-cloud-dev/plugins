use std::collections::{BTreeSet, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{BufReader, Read};
use std::time::Duration;

use acloud::ErrorKind;
use acloud::blobs::{self, Blob};
use acloud::db::{self, statement};
use acloud::jobs;
use acloud::log;
use acloud::prelude::*;

use super::cut::{Cut, Cutter};
use super::hints::{self, Hints};
use super::{FULL, RUNNING, STOPPED};
use crate::hooks::boxes;
use crate::jobs::{Carrying, work};
use crate::labels;
use crate::mailbox;
use crate::store::{self, Arrived, Placed, Turn};
use crate::tables::Import;

const A_READ: usize = 256 * 1024;
const A_WRITE: usize = 256 * 1024;
const ROUNDS: usize = 40;
const LONGEST_RUN: i64 = 8;
const LETTERS_A_ROUND: usize = 10;
const BYTES_A_JOB: u64 = 8 * 1024 * 1024;
const TRIES: u32 = 3;
const SILENT: Duration = Duration::from_secs(1800);

struct Rest<'b> {
    blob: &'b Blob,
    place: u64,
}

impl Read for Rest<'_> {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        let most = u32::try_from(into.len()).unwrap_or(u32::MAX);
        let read = self.blob.read(self.place, most);
        let bytes = read.map_err(|error| std::io::Error::other(error.to_string()))?;
        into[..bytes.len()].copy_from_slice(&bytes);
        self.place += bytes.len() as u64;
        Ok(bytes.len())
    }
}

struct Ready {
    arrived: Arrived,
    hints: Hints,
    delivery: String,
    at: Option<Timestamp>,
}

#[derive(Default)]
struct Round {
    ready: Vec<Ready>,
    broken: i64,
    end: u64,
    over: bool,
}

type Source<'b> = Cutter<BufReader<Rest<'b>>>;

fn one(source: &mut Source<'_>) -> Result<Option<(Cut, Blob)>> {
    let mut upload = blobs::create("message.eml", "message/rfc822")?;
    let mut waiting = Vec::with_capacity(A_WRITE);
    let cut = source.next(&mut |bytes| {
        waiting.extend_from_slice(bytes);
        if waiting.len() < A_WRITE {
            return Ok(());
        }
        upload.write(&waiting)?;
        waiting.clear();
        Ok(())
    })?;
    let Some(cut) = cut else {
        return Ok(None);
    };
    upload.write(&waiting)?;
    Ok(Some((cut, upload.finish()?)))
}

fn key(cut: &Cut, id: Option<&str>) -> String {
    if let Some(id) = id {
        return format!("import:{id}");
    }
    let mut hash = DefaultHasher::new();
    cut.head.hash(&mut hash);
    format!("import:~{:016x}", hash.finish())
}

fn ready(cut: &Cut, blob: Blob) -> Result<Option<Ready>> {
    let hints = hints::read(&cut.head);
    let arrived = store::prepare(blob)?;
    let envelope = arrived.shape.envelope.as_deref();
    let Some(envelope) = envelope.filter(|one| !one.from.is_empty() || one.at.is_some()) else {
        return Ok(None);
    };
    let at = envelope.at.filter(|at| *at > 0);
    let at = at.map(Timestamp::from_unix_seconds);
    Ok(Some(Ready {
        delivery: key(cut, envelope.id.as_deref()),
        at: hints::moment(&cut.envelope).or(at),
        hints,
        arrived,
    }))
}

fn gather(source: &mut Source<'_>, start: u64) -> Result<Round> {
    let mut round = Round {
        end: start,
        ..Round::default()
    };
    for _ in 0..LETTERS_A_ROUND {
        let Some((cut, blob)) = one(source)? else {
            round.over = true;
            break;
        };
        round.end = cut.end;
        match ready(&cut, blob) {
            Ok(Some(one)) if one.hints.gone => {}
            Ok(Some(one)) => round.ready.push(one),
            Ok(None) => round.broken += 1,
            Err(error) => {
                log::info!("a message of an import cannot be read: {error}");
                round.broken += 1;
            }
        }
    }
    Ok(round)
}

struct Known {
    shelves: store::Box,
    keywords: HashMap<String, String>,
}

impl Known {
    fn load(row: &Import, round: &Round) -> Result<Self> {
        let mut names = BTreeSet::new();
        for one in &round.ready {
            names.extend(one.hints.labels.iter().cloned());
        }
        names.extend(row.label.then(|| row.name.clone()));
        Ok(Self {
            shelves: store::Box::open(&row.person)?,
            keywords: labels::keywords_for(&row.person, &names)?,
        })
    }
}

fn place(row: &Import, known: &Known, one: &Ready) -> Result<Placed> {
    let mut names = one.hints.labels.clone();
    names.extend(row.label.then(|| row.name.clone()));
    let kind = one.hints.kind.unwrap_or(match row.inbox {
        true => store::INBOX,
        false => store::ARCHIVE,
    });
    let shelf = known.shelves.of_kind(kind);
    let keywords = names.iter().filter_map(|name| known.keywords.get(name));
    let now = Timestamp::now();
    Ok(Placed {
        folder: shelf.ok_or_else(Error::not_found)?.id.into(),
        at: Some(one.at.unwrap_or(now).min(now)),
        delivery: Some(one.delivery.clone()),
        seen: one.hints.seen,
        answered: one.hints.answered,
        flagged: one.hints.flagged,
        draft: kind == store::DRAFTS,
        keywords: keywords.cloned().collect(),
        ..Placed::default()
    })
}

fn keep(row: &Import, round: &Round) -> Result<()> {
    let turn = Turn::take(&row.person)?;
    let places = Known::load(row, round)?;
    let mut added = 0;
    for one in &round.ready {
        added += i64::from(store::add(&turn, &one.arrived, &place(row, &places, one)?)?.is_some());
    }
    let known = i64::try_from(round.ready.len()).unwrap_or_default() - added;
    let place = i64::try_from(round.end).unwrap_or(i64::MAX);
    let moved = statement(
        "UPDATE import SET place = CASE WHEN $7 THEN 0 ELSE $3 END, added = added + $4, known = known + $5, broken = broken + $6, moved_at = now(),
           state = CASE WHEN NOT $7 THEN state WHEN last THEN 'done' ELSE 'wanting' END,
           before = CASE WHEN $7 THEN before + $3 ELSE before END
         WHERE id = $1 AND place = $2 AND state = 'running'",
    )
    .bind(row.id)
    .bind(row.place)
    .bind(place)
    .bind(added)
    .bind(known)
    .bind(round.broken)
    .bind(round.over)
    .execute()?;
    if moved != 1 {
        return Err(Error::conflict("the import went on elsewhere"));
    }
    if round.over {
        blobs::release(&row.blob)?;
    }
    db::save()
}

fn rounds(mut row: Import) -> Result<bool> {
    let blob = blobs::get(&row.blob)?;
    let start = u64::try_from(row.place).unwrap_or_default();
    let rest = Rest {
        blob: &blob,
        place: start,
    };
    let mut source = Cutter::at(BufReader::with_capacity(A_READ, rest), start);
    let mut end = start;
    let began = Timestamp::now().unix_seconds();
    for _ in 0..ROUNDS {
        let round = gather(&mut source, end)?;
        keep(&row, &round)?;
        end = round.end;
        row.place = i64::try_from(end).unwrap_or(i64::MAX);
        if round.over {
            return Ok(true);
        }
        let took = Timestamp::now().unix_seconds() - began;
        if end - start >= BYTES_A_JOB || took >= LONGEST_RUN {
            break;
        }
    }
    Ok(false)
}

fn stop(id: Id, error: &Error) -> Result<()> {
    log::error!("an import stopped: {error}");
    let Some(row) = Import::find(id)?.filter(|row| row.state == RUNNING) else {
        return Ok(());
    };
    let state = match error.kind() {
        ErrorKind::Limit => FULL,
        _ => STOPPED,
    };
    acloud::live::changed(boxes(&row.person))?;
    Import {
        state: state.to_owned(),
        ..row
    }
    .update()
    .map(drop)
}

pub fn sweep() -> Result<()> {
    let still = Import::query()
        .filter(Import::STATE.eq(RUNNING.to_owned()))
        .filter(Import::MOVED_AT.le(Timestamp::now().minus(SILENT)))
        .all()?;
    for row in still {
        stop(row.id, &Error::internal("no job came back"))?;
    }
    Ok(())
}

pub fn carry(carrying: &Carrying) -> Result<()> {
    let id = Id::from(carrying.import);
    let Some(row) = Import::find(id)?.filter(|row| row.state == RUNNING) else {
        return Ok(());
    };
    let person = row.person.clone();
    match mailbox::on_behalf_of(&person, || rounds(row)) {
        Ok(true) => Ok(()),
        Ok(false) => work::CARRY.enqueue(carrying),
        Err(error) if jobs::attempt() < TRIES => Err(error),
        Err(error) => stop(id, &error),
    }
}
