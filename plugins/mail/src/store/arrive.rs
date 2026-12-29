use std::io::BufRead;

use acloud::blobs::Blob;
use acloud::db::statement;
use acloud::prelude::*;

use super::settle::settle;
use super::tables::{Enclosed, Letter, NewLetter, NewSlot, Slot};
use super::threads;
use super::turn::{Turn, numbers};
use super::ways::way_out;
use crate::mime::{self, Envelope, Part, Who};
use crate::proof::Proof;

const LONGEST_LINE: usize = 2000;
const PREVIEW: usize = 256;
pub const MOST_NAMED: usize = 20;
const LONGEST_NAME: usize = 80;
const READ_FOR_PREVIEW: u64 = 16 * 1024;

pub struct Arrived {
    pub blob: Blob,
    pub shape: Part,
    pub preview: String,
    pub files: bool,
    pub enclosed: Vec<Enclosed>,
    pub proof: Option<Proof>,
}

#[derive(Clone, Default)]
pub struct Placed {
    pub folder: i64,
    pub at: Option<Timestamp>,
    pub delivery: Option<String>,
    pub seen: bool,
    pub answered: bool,
    pub flagged: bool,
    pub deleted: bool,
    pub draft: bool,
    pub keywords: Vec<String>,
}

pub struct Added {
    pub letter: i64,
    pub talk: i64,
    pub uid: i64,
}

fn preview(root: &Part, read: impl Fn(u64, u64) -> Result<Vec<u8>>) -> Result<String> {
    let found = mime::bodies(root);
    let mut text = String::new();
    for part in found
        .plain
        .iter()
        .filter(|part| part.kind.starts_with("text/"))
    {
        let raw = read(part.body, part.size().min(READ_FOR_PREVIEW))?;
        let some = mime::text_of(part, &raw);
        text.push_str(&match part.kind == "text/html" {
            true => mime::html_as_text(&some),
            false => some,
        });
        text.push(' ');
        if text.len() > PREVIEW * 4 {
            break;
        }
    }
    Ok(mime::clean(&text, PREVIEW))
}

pub fn prepare(blob: Blob) -> Result<Arrived> {
    let shape = mime::scan(&mut blob.reader() as &mut dyn BufRead).map_err(Error::internal)?;
    let preview = preview(&shape, |start, size| {
        blob.read(start, u32::try_from(size).unwrap_or(u32::MAX))
    })?;
    let files = mime::bodies(&shape).files;
    let is_drawn = |part: &&Part| {
        part.id.is_some() && part.kind.starts_with("image/") && !part.is_placed("attachment")
    };
    let is_listed = |part: &&Part| !is_drawn(part) && !mime::is_twin(part, &files);
    let shown = files.iter().enumerate().filter(|(_, part)| is_listed(part));
    let enclosed = shown.take(MOST_NAMED).map(|(index, part)| Enclosed {
        index: u32::try_from(index).unwrap_or(u32::MAX),
        name: mime::clean(&mime::file_name(index, part), LONGEST_NAME),
    });
    let enclosed: Vec<Enclosed> = enclosed.collect();
    Ok(Arrived {
        blob,
        shape,
        preview,
        files: !enclosed.is_empty(),
        enclosed,
        proof: None,
    })
}

fn line(people: &[Who]) -> String {
    let mut room = LONGEST_LINE;
    let all: Vec<String> = people
        .iter()
        .map(|one| match (one.name.as_str(), one.address.as_str()) {
            ("", address) => address.to_owned(),
            (name, "") => name.to_owned(),
            (name, address) if name.contains([',', ';', '"', '<', '>']) => {
                format!("\"{}\" <{address}>", name.replace('"', ""))
            }
            (name, address) => format!("{name} <{address}>"),
        })
        .take_while(|one| {
            let size = one.chars().count() + 2;
            let fits = size <= room;
            room = room.saturating_sub(size);
            fits
        })
        .collect();
    mime::clean(&all.join(", "), LONGEST_LINE)
}

pub fn delivered(person: &str, delivery: &str) -> Result<Option<i64>> {
    let found = statement("SELECT id FROM letter WHERE person = $1 AND delivery = $2")
        .bind(person.to_owned())
        .bind(delivery.to_owned())
        .one::<(i64,)>()?;
    Ok(found.map(|(id,)| id))
}

pub fn handed(person: &str, folder: i64, uids: &[i64]) -> Result<Vec<i64>> {
    let found = statement(
        "SELECT h.id FROM slot p JOIN letter l ON l.id = p.letter
         JOIN letter h ON h.person = l.person AND h.id <> l.id
             AND h.delivery = 'handed:' || (l.shape #>> '{envelope,id}')
         WHERE l.person = $1 AND p.folder = $2
         AND p.uid = ANY(cast(cast($3 AS text) AS bigint[]))",
    )
    .bind(person.to_owned())
    .bind(folder)
    .bind(numbers(uids))
    .rows::<(i64,)>()?;
    Ok(found.into_iter().map(|(id,)| id).collect())
}

fn row(turn: &Turn, talk: i64, arrived: &Arrived, placed: &Placed) -> NewLetter {
    let envelope: Envelope = arrived
        .shape
        .envelope
        .as_deref()
        .cloned()
        .unwrap_or_default();
    let address = envelope.from.first().map(|one| one.address.clone());
    let way_out = way_out(&envelope, arrived.proof.as_ref());
    NewLetter {
        person: turn.person.clone(),
        talk,
        blob: arrived.blob.id.clone(),
        size: i64::try_from(arrived.blob.size).unwrap_or(i64::MAX),
        arrived_at: placed.at.unwrap_or_else(Timestamp::now),
        sender: line(&envelope.from),
        recipients: line(&envelope.to),
        copies: line(&envelope.cc),
        subject: envelope.subject,
        topic: envelope.topic,
        address: address.unwrap_or_default(),
        files: arrived.files,
        preview: arrived.preview.clone(),
        delivery: placed.delivery.clone(),
        shape: Json(arrived.shape.clone()),
        proof: arrived.proof.clone().map(Json),
        enclosed: Some(Json(arrived.enclosed.clone())),
        way_out: Some(way_out),
    }
}

pub fn uids(turn: &Turn, folder: i64, count: i64) -> Result<i64> {
    let found = statement(
        "UPDATE shelf SET next_uid = next_uid + $2, seq = $3
         WHERE id = $1 AND person = $4 RETURNING next_uid - $2",
    )
    .bind(folder)
    .bind(count)
    .bind(turn.seq)
    .bind(turn.person.clone())
    .one::<(i64,)>()?;
    found.map(|(uid,)| uid).ok_or_else(Error::not_found)
}

pub fn add(turn: &Turn, arrived: &Arrived, placed: &Placed) -> Result<Option<Added>> {
    if let Some(key) = &placed.delivery
        && delivered(&turn.person, key)?.is_some()
    {
        return Ok(None);
    }
    let envelope = arrived
        .shape
        .envelope
        .as_deref()
        .cloned()
        .unwrap_or_default();
    let uid = uids(turn, placed.folder, 1)?;
    let found = threads::assign(turn, &envelope)?;
    let letter = Letter::insert(row(turn, found.talk, arrived, placed))?.id;
    Slot::insert(NewSlot {
        folder: placed.folder,
        uid,
        letter: letter.into(),
        seq: turn.seq,
        seen: placed.seen,
        answered: placed.answered,
        flagged: placed.flagged,
        deleted: placed.deleted,
        draft: placed.draft,
        keywords: Json(super::change::sorted(&placed.keywords)),
        since: Timestamp::now(),
    })?;
    arrived.blob.keep()?;
    let mut talks = found.joined;
    talks.push(found.talk);
    settle(turn, &talks)?;
    Ok(Some(Added {
        letter: letter.into(),
        talk: found.talk,
        uid,
    }))
}
