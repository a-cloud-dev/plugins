use std::collections::HashMap;
use std::time::Duration;

use crate::messenger as chat;
use acloud::blobs::{self, Blob};
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;

use crate::messages::MessageView;
use crate::tables::MediaCopy;

const MOST_NEW: usize = 8;
const MOST_BYTES: u64 = 20 * 1024 * 1024;
const KEPT: Duration = Duration::from_secs(14 * 86_400);

pub fn copies(messages: &[&MessageView]) -> Result<Vec<Blob>> {
    let mut wanted: Vec<(String, u64)> = messages
        .iter()
        .filter_map(|message| message.file.as_ref())
        .map(|file| (file.address.clone(), file.size))
        .collect();
    wanted.dedup();
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let known: HashMap<String, Blob> = MediaCopy::query()
        .filter(MediaCopy::ADDRESS.is_in(wanted.iter().map(|(address, _)| address.clone())))
        .all()?
        .into_iter()
        .map(|copy| (copy.address, copy.blob.0))
        .collect();
    let mut fresh = 0;
    let mut found = Vec::new();
    for (address, size) in wanted.into_iter().rev() {
        if let Some(blob) = known.get(&address) {
            found.push(named(blob, &address));
        } else if fresh < MOST_NEW && size <= MOST_BYTES {
            fresh += 1;
            if let Ok(blob) = acloud::db::attempt(|| copied(&address)) {
                found.push(named(&blob, &address));
            }
        }
    }
    Ok(found)
}

fn named(blob: &Blob, address: &str) -> Blob {
    let mut shown = blob.clone();
    address.clone_into(&mut shown.name);
    shown
}

fn copied(address: &str) -> Result<Blob> {
    let blob = chat::media(address)?;
    blob.keep()?;
    acloud::db::statement(
        r#"INSERT INTO "media_copy" ("address", "blob", "made_at") VALUES ($1, $2, $3)
            ON CONFLICT ("address") DO UPDATE SET "blob" = excluded."blob""#,
    )
    .bind(address.to_owned())
    .bind(Json(blob.clone()))
    .bind(Timestamp::now())
    .execute()?;
    Ok(blob)
}

pub fn with_files(mut answer: Answer, copies: &[Blob]) -> Answer {
    for blob in copies {
        let address = blob.name.as_str();
        answer = answer.file(&format!("d:{address}"), blob, Presentation::Download);
        if blob.media_type.starts_with("image/") {
            answer = answer.file(&format!("i:{address}"), blob, Presentation::Thumbnail);
        }
    }
    answer
}

pub fn forget_old() -> Result<()> {
    let old = MediaCopy::query()
        .filter(MediaCopy::MADE_AT.lt(Timestamp::now().minus(KEPT)))
        .page(Page {
            offset: 0,
            limit: Page::MAX_LIMIT,
        })
        .all()?;
    for copy in old {
        blobs::release(&copy.blob.0.id)?;
        MediaCopy::delete(copy.id)?;
    }
    Ok(())
}
