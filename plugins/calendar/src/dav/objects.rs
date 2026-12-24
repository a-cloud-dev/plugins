use acloud::http::Response;

use super::boxes::{self, Kind};
use super::path::parts;
use super::propfind::open;
use super::refusal::{Answer, Refusal};
use super::rows::{content_type, http_date};
use super::{Call, plain};
use crate::schedule;
use crate::store::{self, Condition, Kept, LARGEST_EVENT, Transfer, is_shared_name};

fn unquote(tag: &str) -> &str {
    let tag = tag.trim();
    let tag = tag.strip_prefix("W/").unwrap_or(tag);
    tag.strip_prefix('"')
        .and_then(|inner| inner.strip_suffix('"'))
        .unwrap_or(tag)
}

fn tag_in_if(value: &str) -> Option<&str> {
    let (_, rest) = value.split_once('[')?;
    let (tag, others) = rest.split_once(']')?;
    (!value.contains("Not ") && !others.contains('[')).then_some(tag)
}

fn condition(call: &Call) -> Condition {
    if call
        .header("if-none-match")
        .is_some_and(|value| value.trim() == "*")
    {
        return Condition::Absent;
    }
    let wanted = call
        .header("if-match")
        .or_else(|| call.header("if").and_then(tag_in_if));
    match wanted {
        Some(value) if value.trim() != "*" && !value.contains(',') => {
            Condition::Etag(unquote(value).to_owned())
        }
        _ => Condition::None,
    }
}

fn kept(kept: &Kept) -> Response {
    let status = if kept.is_new { 201 } else { 204 };
    plain(status, &[("etag", &format!("\"{}\"", kept.etag))])
}

pub fn get(call: &Call, is_head: bool) -> Answer<Response> {
    let place = call.place();
    let [calendar, event] = place.as_slice() else {
        return Err(outside(&place));
    };
    if let Some(kind) = Kind::of(calendar) {
        return boxes::get(kind, event, is_head);
    }
    let object = store::one(&open(calendar)?, event)?;
    let head = &object.head;
    let body = if is_head {
        Vec::new()
    } else {
        object.data.into_bytes()
    };
    let mut response = Response::new(200, &content_type(&head.kind), body);
    response.headers.extend([
        ("etag".to_owned(), format!("\"{}\"", head.etag())),
        ("last-modified".to_owned(), http_date(head.changed)),
    ]);
    Ok(response)
}

fn outside(place: &[&str]) -> Refusal {
    match place {
        [name] => match open(name) {
            Ok(_) => Refusal::not_allowed("Objects live inside a calendar"),
            Err(refusal) => refusal,
        },
        _ => Refusal::not_allowed("Objects live inside a calendar"),
    }
}

pub fn put(call: &Call) -> Answer<Response> {
    let place = call.place();
    let [calendar, event] = place.as_slice() else {
        return Err(Refusal::not_allowed("Objects live inside a calendar"));
    };
    let data = call.body(LARGEST_EVENT)?;
    if Kind::of(calendar).is_some() {
        let reason = "Scheduling messages are written by the server";
        return Err(Refusal::forbidden(reason));
    }
    let access = open(calendar)?;
    access.require_write()?;
    let old = store::named(&access, &[(*event).to_owned()])?;
    if let Some(old) = old.first() {
        access.require_full(&old.class)?;
    }
    let written = schedule::put(&access, event, data, &condition(call))?;
    store::tell(&access.calendar)?;
    Ok(kept(&written.kept))
}

pub fn delete(call: &Call) -> Answer<Response> {
    match call.place().as_slice() {
        [name] if Kind::of(name).is_some() => {
            Err(Refusal::forbidden("The scheduling boxes cannot be deleted"))
        }
        [name] if is_shared_name(name) => {
            store::leave(&open(name)?)?;
            Ok(plain(204, &[]))
        }
        [name] => {
            store::delete(&open(name)?.calendar)?;
            Ok(plain(204, &[]))
        }
        [name, letter] if let Some(kind) = Kind::of(name) => boxes::delete(kind, letter),
        [calendar, event] => {
            let access = open(calendar)?;
            access.require_write()?;
            let old = store::named(&access, &[(*event).to_owned()])?;
            let old = old.first().ok_or_else(Refusal::not_found)?;
            access.require_full(&old.class)?;
            let condition = match call.header("if-match").map(unquote) {
                Some(tag) if tag != "*" => Condition::Etag(tag.to_owned()),
                _ => Condition::None,
            };
            schedule::remove(&access, event, &condition)?;
            store::tell(&access.calendar)?;
            Ok(plain(204, &[]))
        }
        _ => Err(Refusal::not_allowed("The home cannot be deleted")),
    }
}

pub fn transfer(call: &Call, is_move: bool) -> Answer<Response> {
    let place = call.place();
    let [from, name] = place.as_slice() else {
        return Err(Refusal::not_allowed("Only objects can be copied or moved"));
    };
    let path = call
        .header("destination")
        .ok_or_else(|| Refusal::bad_request("The Destination header is required"))?;
    let elsewhere = || Refusal::forbidden("Objects can only go to your own calendars");
    let target = parts(path).ok_or_else(elsewhere)?;
    let [account, to, new_name] = target.as_slice() else {
        let reason = "The destination must be an object in a calendar";
        return Err(Refusal::bad_request(reason));
    };
    if !account.eq_ignore_ascii_case(&call.account) {
        return Err(elsewhere());
    }
    if is_shared_name(from) || is_shared_name(to) {
        let reason = "Objects cannot be copied or moved to or from shared calendars";
        return Err(Refusal::forbidden(reason));
    }
    let may_replace = call
        .header("overwrite")
        .is_none_or(|value| !value.trim().eq_ignore_ascii_case("f"));
    let (from, to) = (open(from)?.calendar, open(to)?.calendar);
    let done = store::transfer(&Transfer {
        from: &from,
        name,
        to: &to,
        new_name,
        is_move,
        may_replace,
    })?;
    store::tell(&from)?;
    store::tell(&to)?;
    Ok(kept(&done))
}
