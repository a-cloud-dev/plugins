use std::collections::HashSet;

use acloud::blobs::Blob;
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;

use crate::messages::{FileView, MessageView};
use crate::messenger as chat;

const MOST_FILES: usize = 20;

pub fn offered<'a>(
    messages: impl Iterator<Item = &'a MessageView>,
    first: Option<&str>,
) -> Result<Vec<Blob>> {
    let wanted = in_turn(messages.filter_map(|message| message.file.as_ref()), first);
    chat::blobs(wanted.iter().map(|file| file.address.clone()).collect())
}

fn in_turn<'a>(
    files: impl Iterator<Item = &'a FileView>,
    first: Option<&str>,
) -> Vec<&'a FileView> {
    let mut seen = HashSet::new();
    let mut wanted: Vec<&FileView> = files
        .filter(|file| seen.insert(file.address.as_str()))
        .collect();
    wanted.sort_by_key(|file| Some(file.address.as_str()) != first);
    let mut room = MOST_FILES;
    wanted
        .into_iter()
        .take_while(|file| {
            let ways = if is_picture(&file.media_type) { 2 } else { 1 };
            let fits = room >= ways;
            room = room.saturating_sub(ways);
            fits
        })
        .collect()
}

fn is_picture(media_type: &str) -> bool {
    media_type.starts_with("image/")
}

pub fn mark_ready(messages: &mut [MessageView], blobs: &[Blob]) {
    for file in messages
        .iter_mut()
        .filter_map(|message| message.file.as_mut())
    {
        file.ready = blobs.iter().any(|blob| blob.id == file.address);
    }
}

pub fn with_files(mut answer: Answer, blobs: &[Blob]) -> Answer {
    for blob in blobs {
        let address = blob.id.as_str();
        answer = answer.file(&format!("d:{address}"), blob, Presentation::Download);
        if is_picture(&blob.media_type) {
            answer = answer.file(&format!("i:{address}"), blob, Presentation::Thumbnail);
        }
    }
    answer
}

#[cfg(test)]
mod tests {
    use super::{FileView, in_turn};

    fn file(address: &str, media_type: &str) -> FileView {
        FileView {
            address: address.to_owned(),
            name: address.to_owned(),
            media_type: media_type.to_owned(),
            size: 1,
            ready: false,
        }
    }

    fn turns(first: Option<&str>) -> Vec<String> {
        let files = ["new", "older", "new", "oldest"].map(|name| file(name, "application/pdf"));
        let wanted = in_turn(files.iter(), first);
        wanted
            .into_iter()
            .map(|file| file.address.clone())
            .collect()
    }

    #[test]
    fn newest_files_come_first_and_once_unless_an_old_one_is_asked_for() {
        assert_eq!(turns(None), ["new", "older", "oldest"]);
        assert_eq!(turns(Some("oldest")), ["oldest", "new", "older"]);
        assert_eq!(turns(Some("elsewhere")), ["new", "older", "oldest"]);
    }

    #[test]
    fn a_page_offers_no_more_files_than_it_may_carry() {
        let files: Vec<FileView> = (0..30)
            .map(|at| file(&at.to_string(), "image/png"))
            .collect();
        assert_eq!(in_turn(files.iter(), None).len(), 10);
        assert_eq!(in_turn(files.iter(), Some("29"))[0].address, "29");
    }
}
