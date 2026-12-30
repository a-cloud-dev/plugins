use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::types::{Head, Letter};
use super::{LETTERS_AT_ONCE, TALKS_AT_ONCE, names, number, numbers, person};
use crate::drawn;
use crate::mime;
use crate::proof::Proof;
use crate::store::{self, Content};

const LONGEST_TEXT: usize = 200 * 1024;
const TEXT_AT_ONCE: usize = 1024 * 1024;

pub fn heads(talks: &[String]) -> Result<Vec<Head>> {
    let person = person()?;
    let mut found = Vec::new();
    for some in talks.chunks(TALKS_AT_ONCE) {
        found.extend(store::rows(
            &person,
            &store::of_talks(&person, &numbers(some))?,
        )?);
    }
    Ok(found.into_iter().map(Head::from).collect())
}

pub fn lines(ids: &[String]) -> Result<Vec<Head>> {
    let found = store::rows(&person()?, &numbers(ids))?;
    Ok(found.into_iter().map(Head::from).collect())
}

pub fn failed(ids: &[String]) -> Result<Vec<String>> {
    judged(ids, Proof::has_failed)
}

pub fn unsure(ids: &[String]) -> Result<Vec<String>> {
    judged(ids, |proof| !proof.is_certain())
}

fn judged(ids: &[String], is_one: fn(&Proof) -> bool) -> Result<Vec<String>> {
    let found = store::judged(&person()?, &numbers(ids), is_one)?;
    Ok(names(&found))
}

pub fn marked(folder: &str, word: &str, limit: i64) -> Result<Vec<Head>> {
    let person = person()?;
    let ids = store::marked(&person, number(folder)?, word, limit)?;
    let found = store::rows(&person, &ids)?;
    Ok(found.into_iter().map(Head::from).collect())
}

pub fn written_to(addresses: &[String]) -> Result<Vec<String>> {
    store::written_to(&person()?, addresses)
}

pub fn lately_read(folder: &str, limit: i64) -> Result<Vec<String>> {
    store::lately_read(&person()?, number(folder)?, limit)
}

pub fn unanswered(sent: &str, word: &str) -> Result<Vec<Head>> {
    let person = person()?;
    let ids = store::unanswered(&person, number(sent)?, word)?;
    let mut found = store::rows(&person, &ids)?;
    found.reverse();
    Ok(found.into_iter().map(Head::from).collect())
}

pub fn letters(ids: &[String]) -> Result<Vec<Letter>> {
    let room = TEXT_AT_ONCE / ids.len().clamp(1, LETTERS_AT_ONCE);
    read(ids, room.min(LONGEST_TEXT))
}

pub fn letters_without_text(ids: &[String]) -> Result<Vec<Letter>> {
    read(ids, 0)
}

fn read(ids: &[String], room: usize) -> Result<Vec<Letter>> {
    let person = person()?;
    let mut found = Vec::new();
    for some in ids.chunks(LETTERS_AT_ONCE) {
        let some = numbers(some);
        let mut contents = store::contents(&person, &some)?;
        for row in store::rows(&person, &some)? {
            let place = contents.iter().position(|one| one.id == row.id);
            let content = contents.swap_remove(place.ok_or_else(Error::not_found)?);
            let text = match room {
                0 => String::new(),
                _ => {
                    let blob = blobs::get(&content.blob)?;
                    drawn::text_of(&blob, &content.shape, room)?.0
                }
            };
            found.push(Letter::of(row.into(), content, text));
        }
    }
    Ok(found)
}

pub fn letter(id: &str) -> Result<Letter> {
    still(id)?.ok_or_else(Error::not_found)
}

pub fn still(id: &str) -> Result<Option<Letter>> {
    Ok(letters(&[id.to_owned()])?.pop())
}

pub(super) fn content(id: &str) -> Result<Content> {
    let mut found = store::contents(&person()?, &[number(id)?])?;
    found.pop().ok_or_else(Error::not_found)
}

pub fn part(message: &str, index: u32) -> Result<Blob> {
    let content = content(message)?;
    let index = index as usize;
    let files = mime::bodies(&content.shape).files;
    let part = *files.get(index).ok_or_else(Error::not_found)?;
    let source = crate::letter::Source::Part {
        blob: content.blob.clone(),
        part: Box::new(part.clone()),
    };
    let mut upload = blobs::create(&mime::file_name(index, part), &part.kind)?;
    source.each(|bytes| upload.write(&bytes))?;
    upload.finish()
}

pub struct Drawn {
    pub blocks: Vec<Value>,
    pub pictures: Vec<u32>,
    pub hidden: u32,
    pub is_cut: bool,
    pub read: usize,
}

pub fn drawn(message: &str, room: usize, html: usize) -> Result<Drawn> {
    let content = content(message)?;
    let found = drawn::draw(&blobs::get(&content.blob)?, &content.shape, room, html)?;
    let small = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    Ok(Drawn {
        blocks: found.blocks,
        pictures: found.pictures.into_iter().map(small).collect(),
        hidden: small(found.hidden),
        is_cut: found.is_cut,
        read: found.read,
    })
}

pub fn source(message: &str) -> Result<Blob> {
    blobs::get(&content(message)?.blob)
}
