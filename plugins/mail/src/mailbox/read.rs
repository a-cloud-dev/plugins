use acloud::blobs::{self, Blob};
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::types::{Head, Letter};
use super::{LETTERS_AT_ONCE, TALKS_AT_ONCE, number, numbers, person};
use crate::drawn;
use crate::mime;
use crate::store::{self, Content};

const LONGEST_TEXT: usize = 200 * 1024;

pub fn heads(talks: &[String]) -> Result<Vec<Head>> {
    let person = person()?;
    let mut found = Vec::new();
    for some in talks.chunks(TALKS_AT_ONCE) {
        found.extend(store::rows(&person, &numbers(some), true)?);
    }
    Ok(found.into_iter().map(Head::from).collect())
}

pub fn lines(ids: &[String]) -> Result<Vec<Head>> {
    let found = store::rows(&person()?, &numbers(ids), false)?;
    Ok(found.into_iter().map(Head::from).collect())
}

pub fn letters(ids: &[String]) -> Result<Vec<Letter>> {
    let person = person()?;
    let mut found = Vec::new();
    for some in ids.chunks(LETTERS_AT_ONCE) {
        let some = numbers(some);
        let mut contents = store::contents(&person, &some)?;
        for row in store::rows(&person, &some, false)? {
            let place = contents.iter().position(|one| one.id == row.id);
            let content = contents.swap_remove(place.ok_or_else(Error::not_found)?);
            let blob = blobs::get(&content.blob)?;
            let (text, _) = drawn::text_of(&blob, &content.shape, LONGEST_TEXT)?;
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
}

pub fn drawn(message: &str, room: usize) -> Result<Drawn> {
    let content = content(message)?;
    let found = drawn::draw(&blobs::get(&content.blob)?, &content.shape, room)?;
    let small = |count: usize| u32::try_from(count).unwrap_or(u32::MAX);
    Ok(Drawn {
        blocks: found.blocks,
        pictures: found.pictures.into_iter().map(small).collect(),
        hidden: small(found.hidden),
        is_cut: found.is_cut,
    })
}

pub fn source(message: &str) -> Result<Blob> {
    blobs::get(&content(message)?.blob)
}
