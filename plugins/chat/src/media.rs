use std::collections::{HashMap, HashSet};
use std::time::Duration;

use crate::messenger as chat;
use acloud::blobs::{self, Blob};
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;

use crate::messages::{FileView, MessageView};
use crate::tables::MediaCopy;

const MOST_NEW: usize = 8;
const MOST_BYTES: u64 = 20 * 1024 * 1024;
const KEPT: Duration = Duration::from_secs(14 * 86_400);

pub fn copies<'a>(
    messages: impl Iterator<Item = &'a MessageView>,
    first: Option<&str>,
) -> Result<Vec<Blob>> {
    let wanted = in_turn(messages.filter_map(|message| message.file.as_ref()), first);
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
    for (address, size) in wanted {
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

fn in_turn<'a>(
    files: impl Iterator<Item = &'a FileView>,
    first: Option<&str>,
) -> Vec<(String, u64)> {
    let mut seen = HashSet::new();
    let mut wanted: Vec<(String, u64)> = files
        .filter(|file| seen.insert(file.address.as_str()))
        .map(|file| (file.address.clone(), file.size))
        .collect();
    wanted.sort_by_key(|(address, _)| Some(address.as_str()) != first);
    wanted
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

pub fn mark_ready(messages: &mut [MessageView], copies: &[Blob]) {
    for file in messages
        .iter_mut()
        .filter_map(|message| message.file.as_mut())
    {
        file.ready = copies.iter().any(|blob| blob.name == file.address);
    }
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

#[cfg(test)]
mod tests {
    use super::{FileView, in_turn};

    fn file(address: &str) -> FileView {
        FileView {
            address: address.to_owned(),
            name: address.to_owned(),
            media_type: "application/pdf".to_owned(),
            size: 1,
            ready: false,
        }
    }

    fn turns(first: Option<&str>) -> Vec<String> {
        let files = ["new", "older", "new", "oldest"].map(file);
        let wanted = in_turn(files.iter(), first);
        wanted.into_iter().map(|(address, _)| address).collect()
    }

    #[test]
    fn newest_files_come_first_and_once_unless_an_old_one_is_asked_for() {
        assert_eq!(turns(None), ["new", "older", "oldest"]);
        assert_eq!(turns(Some("oldest")), ["oldest", "new", "older"]);
        assert_eq!(turns(Some("elsewhere")), ["new", "older", "oldest"]);
    }
}
