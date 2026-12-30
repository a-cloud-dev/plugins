use acloud::db::statement;
use acloud::prelude::*;

const PART: usize = 256 * 1024;
const LETTERS: i32 = 64 * 1024;

#[derive(Clone, Copy)]
pub enum Place {
    Entry,
    Content,
}

#[data]
pub struct Part {
    pub text: String,
    pub is_last: bool,
}

pub fn part(place: Place, id: Id, number: i32) -> Result<Part> {
    let text = match place {
        Place::Entry => "SELECT substr(body, $2, $3) FROM entry WHERE id = $1",
        Place::Content => "SELECT substr(body, $2, $3) FROM content WHERE id = $1",
    };
    let from = number.max(0).saturating_mul(LETTERS).saturating_add(1);
    let found: Option<(String,)> = statement(text).bind(id).bind(from).bind(LETTERS).one()?;
    let (text,) = found.ok_or_else(Error::not_found)?;
    let is_last = i32::try_from(text.chars().count())? < LETTERS;
    Ok(Part { text, is_last })
}

pub fn read(place: Place, id: Id) -> Result<String> {
    let mut whole = String::new();
    for number in 0.. {
        let part = part(place, id, number)?;
        whole.push_str(&part.text);
        if part.is_last {
            break;
        }
    }
    Ok(whole)
}

fn cut(text: &str) -> (&str, &str) {
    let mut end = text.len().min(PART);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.split_at(end)
}

pub fn split(text: &mut String) -> String {
    let end = cut(text).0.len();
    text.split_off(end)
}

pub fn append(place: Place, id: Id, text: &str) -> Result<()> {
    let mut rest = text;
    while !rest.is_empty() {
        let (part, left) = cut(rest);
        let text = match place {
            Place::Entry => "UPDATE entry SET body = body || $2 WHERE id = $1",
            Place::Content => "UPDATE content SET body = body || $2 WHERE id = $1",
        };
        statement(text).bind(id).bind(part.to_owned()).execute()?;
        rest = left;
    }
    Ok(())
}

pub fn write(entry: Id, text: &str) -> Result<()> {
    let (first, rest) = cut(text);
    statement("UPDATE entry SET body = $2, size = $3, changed_at = $4 WHERE id = $1")
        .bind(entry)
        .bind(first.to_owned())
        .bind(i64::try_from(text.len())?)
        .bind(Timestamp::now())
        .execute()?;
    append(Place::Entry, entry, rest)
}
