use acloud::blobs;
use acloud::prelude::*;

use super::errands::{Outgoing, dispatch, may_post};
use super::head;
use super::post::{HEAD, rewritten};
use super::receive::deliver;
use crate::forwarding;
use crate::jobs::Passing;
use crate::store::{self, Turn};

const MARK: &str = "x-forwarded-for";

pub fn forward(passing: &Passing) -> Result<()> {
    let person = &passing.person;
    if !forwarding::confirmed(person)?.contains(&passing.to) {
        return Ok(());
    }
    let held = store::contents(person, &[passing.letter])?;
    let own = store::addresses(person)?;
    let (Some(held), Some(from)) = (held.first(), own.first()) else {
        return Ok(());
    };
    let blob = blobs::get(&held.blob)?;
    let start = blob.read(0, HEAD)?;
    let Ok(head) = head::read(&start) else {
        return Ok(());
    };
    if own.iter().any(|address| head.says(MARK, address)) {
        return Ok(());
    }
    let sender = if head.says("return-path", "<>") {
        ""
    } else {
        from
    };
    let mut written = format!(
        "X-Forwarded-For: {from}\r\nX-Forwarded-To: {}\r\n",
        passing.to
    )
    .into_bytes();
    written.extend(head.cleaned());
    let blob = rewritten(&blob, &written, head.size)?;
    let mark = store::parse_address(&passing.to);
    if let Some(owner) = mark.as_ref().map(store::owner).transpose()?.flatten() {
        let mut arrived = store::prepare(blob)?;
        arrived.proof = held.proof.clone();
        return deliver(&Turn::take(&owner)?, &arrived, "");
    }
    if !may_post(person, 1)? {
        return Ok(());
    }
    let outgoing = Outgoing {
        person,
        parcel: None,
        sender,
        blob: &blob,
        is_german: passing.german,
        is_signed: false,
    };
    dispatch(&outgoing, std::slice::from_ref(&passing.to))
}
