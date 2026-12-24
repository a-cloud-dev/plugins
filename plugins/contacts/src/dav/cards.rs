use acloud::http::Response;

use super::books::is_shared_name;
use super::path::parts_of_href;
use super::refusal::{Answer, Refusal};
use super::rows::{CONTENT_TYPE, http_date};
use super::{Call, plain};
use crate::shelf::{self, Condition, Kept, LARGEST_CARD, Transfer};

const LONGEST_NAME: usize = 250;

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

fn condition(call: &Call<'_>) -> Condition {
    let refused = call.header("if-none-match");
    if refused.is_some_and(|value| value.trim() == "*") {
        return Condition::Absent;
    }
    let wanted = call.header("if-match");
    match wanted.or_else(|| call.header("if").and_then(tag_in_if)) {
        Some(value) if value.trim() == "*" => Condition::Present,
        Some(value) => Condition::Etag(unquote(value).to_owned()),
        None => Condition::None,
    }
}

fn kept(kept: &Kept) -> Response {
    let status = if kept.is_new { 201 } else { 204 };
    if !kept.is_as_sent {
        return plain(status, &[]);
    }
    plain(status, &[("etag", &format!("\"{}\"", kept.etag))])
}

fn outside(call: &Call<'_>) -> Refusal {
    let refused = Refusal::not_allowed("Contacts live inside an address book");
    match call.place().as_slice() {
        [book] => match call.library().and_then(|library| library.take(book)) {
            Ok(_) => refused,
            Err(refusal) => refusal,
        },
        _ => refused,
    }
}

pub fn get(call: &Call<'_>, is_head: bool) -> Answer<Response> {
    let place = call.place();
    let [book, card] = place.as_slice() else {
        return Err(outside(call));
    };
    let book = call.library()?.take(book)?;
    let mut heads = shelf::named(&book.shelf, &[(*card).to_owned()])?;
    let head = heads.pop().ok_or_else(Refusal::not_found)?;
    let etag = format!("\"{}\"", head.etag);
    let known = call.header("if-none-match");
    if known.is_some_and(|tags| tags.split(',').any(|tag| unquote(tag) == head.etag)) {
        return Ok(plain(304, &[("etag", &etag)]));
    }
    let changed = http_date(head.changed);
    let body = if is_head {
        String::new()
    } else {
        let read = shelf::read(vec![head])?.pop();
        read.ok_or_else(Refusal::not_found)?.1
    };
    let mut response = Response::new(200, CONTENT_TYPE, body);
    response.headers.extend([
        ("etag".to_owned(), etag),
        ("last-modified".to_owned(), changed),
    ]);
    Ok(response)
}

fn check_name(name: &str) -> Answer<()> {
    let is_plain = name.len() <= LONGEST_NAME && !name.contains(char::is_control);
    if is_plain {
        return Ok(());
    }
    Err(Refusal::bad_request("The name of the contact is too long"))
}

pub fn put(call: &Call<'_>) -> Answer<Response> {
    let place = call.place();
    let [book, card] = place.as_slice() else {
        return Err(outside(call));
    };
    check_name(card)?;
    let data = call.body(LARGEST_CARD)?.to_owned();
    let book = call.library()?.take(book)?;
    let done = shelf::put(&book.shelf, card, data, &condition(call))?;
    Ok(kept(&done))
}

pub fn delete(call: &Call<'_>) -> Answer<Response> {
    let place = call.place();
    let (name, card) = match place.as_slice() {
        [name] => (name, None),
        [name, card] => (name, Some(card)),
        _ => return Err(Refusal::not_allowed("The home cannot be deleted")),
    };
    let book = call.library()?.take(name)?;
    match card {
        Some(card) => shelf::remove(&book.shelf, card, &condition(call))?,
        None if book.owner.is_none() => shelf::delete(&book.shelf)?,
        None => shelf::leave(&book.shelf).map_err(|error| match error.kind() {
            acloud::ErrorKind::Invalid => Refusal::forbidden(error.message()),
            _ => error.into(),
        })?,
    }
    Ok(plain(204, &[]))
}

pub fn transfer(call: &Call<'_>, is_move: bool) -> Answer<Response> {
    let place = call.place();
    let [from, uri] = place.as_slice() else {
        let reason = "Only contacts can be copied or moved";
        return Err(Refusal::not_allowed(reason));
    };
    let path = call
        .header("destination")
        .ok_or_else(|| Refusal::bad_request("The Destination header is required"))?;
    let elsewhere = || Refusal::forbidden("Contacts can only go to your own address books");
    let target = parts_of_href(path).ok_or_else(elsewhere)?;
    let [account, to, new_uri] = target.as_slice() else {
        let reason = "The destination must be a contact in an address book";
        return Err(Refusal::bad_request(reason));
    };
    if !account.eq_ignore_ascii_case(call.who.account) {
        return Err(elsewhere());
    }
    if is_shared_name(from) || is_shared_name(to) {
        let reason = "Contacts cannot be copied or moved to or from shared address books";
        return Err(Refusal::forbidden(reason));
    }
    check_name(new_uri)?;
    let may_replace = call
        .header("overwrite")
        .is_none_or(|value| !value.trim().eq_ignore_ascii_case("f"));
    let library = call.library()?;
    let missing = |_| Refusal::conflict("The destination address book does not exist");
    let done = shelf::transfer(&Transfer {
        from: &library.find(from)?.shelf,
        uri,
        to: &library.find(to).map_err(missing)?.shelf,
        new_uri,
        is_move,
        may_replace,
    })?;
    Ok(kept(&done))
}
