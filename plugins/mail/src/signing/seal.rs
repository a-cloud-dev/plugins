use std::collections::BTreeSet;

use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::secrets;

use super::keys;
use crate::letter::base64;
use crate::office::head;
use crate::proof::canon::{Body, Form, Hash, name_of};
use crate::proof::{fields, sealed};

const PIECE: u32 = 256 * 1024;
const MOST_AT_ONCE: usize = 64 * 1024;
const WIDTH: usize = 72;
const NEVER_ADDED: [&str; 15] = [
    "from",
    "sender",
    "reply-to",
    "to",
    "cc",
    "subject",
    "date",
    "message-id",
    "in-reply-to",
    "references",
    "mime-version",
    "content-type",
    "content-transfer-encoding",
    "content-disposition",
    "auto-submitted",
];
const LISTED: [&str; 5] = [
    "list-id",
    "list-post",
    "list-help",
    "list-unsubscribe",
    "list-unsubscribe-post",
];

fn body_of(blob: &Blob, head: usize) -> Result<Hash> {
    let mut body = Body::new(Form::Relaxed);
    let mut place = head as u64;
    let mut is_first = true;
    while place < blob.size {
        let some = blob.read(place, PIECE)?;
        if some.is_empty() {
            return Err(Error::invalid("the message could not be read"));
        }
        place += some.len() as u64;
        let blank = match std::mem::take(&mut is_first) {
            true if some.starts_with(b"\r\n") => 2,
            true => 1,
            false => 0,
        };
        body.feed(&some[blank..]);
    }
    Ok(body.end().0)
}

fn folded(text: &[u8]) -> String {
    let lines: Vec<_> = text.chunks(WIDTH).map(String::from_utf8_lossy).collect();
    lines.join("\r\n\t ")
}

fn named(fields: &[&[u8]]) -> Vec<String> {
    let present = fields.iter().map(|field| name_of(field));
    let mut names: Vec<String> = present
        .filter(|name| NEVER_ADDED.contains(&name.as_str()) || LISTED.contains(&name.as_str()))
        .collect();
    names.extend(NEVER_ADDED.map(str::to_owned));
    names
}

pub fn seal(blob: &Blob, failed: &mut BTreeSet<String>) -> Result<Option<String>> {
    let start = blob.read(0, PIECE)?;
    let Ok(head) = head::read(&start) else {
        acloud::log::warn!("a mail leaves unsigned, its head cannot be read");
        return Ok(Some(String::new()));
    };
    let whole = &start[..head.size];
    let from = head.only_address("from").unwrap_or_default();
    let Some((domain, key)) = keys::in_use(&from)? else {
        return Ok(Some(String::new()));
    };
    if key.is_empty() || failed.contains(&domain) {
        return Ok(None);
    }
    let fields = fields(whole);
    let named = named(&fields);
    let now = Timestamp::now().unix_seconds();
    let mut own = format!(
        "DKIM-Signature: v=1; a=rsa-sha256; c=relaxed/relaxed; d={domain};\r\n\ts={key}; t={now}; x={};\r\n\th={};\r\n\tbh={};\r\n\tb=",
        now + keys::OVERLAP,
        named.join(":\r\n\t "),
        folded(&base64(&body_of(blob, head.size)?)),
    );
    let bytes = sealed(&fields, &named, own.as_bytes(), Form::Relaxed);
    if bytes.len() > MOST_AT_ONCE {
        let size = bytes.len();
        acloud::log::warn!("a mail of {domain} leaves unsigned, its head has {size} bytes");
        return Ok(Some(String::new()));
    }
    let signed = secrets::sign(&key, &bytes);
    let signed = signed.inspect_err(|_| {
        failed.insert(domain);
    })?;
    own.push_str(&folded(&base64(&signed)));
    own.push_str("\r\n");
    Ok(Some(own))
}
