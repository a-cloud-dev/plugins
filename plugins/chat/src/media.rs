use std::collections::HashSet;

use acloud::blobs::Blob;
use acloud::pages::{Answer, Presentation};
use acloud::prelude::*;

use crate::messages::{FileView, MessageView};
use crate::messenger as chat;

const MOST_FILES: usize = 20;

pub enum Carried {
    Own(Blob),
    Linked { address: String, node: String },
}

impl Carried {
    fn address(&self) -> &str {
        match self {
            Self::Own(blob) => &blob.id,
            Self::Linked { address, .. } => address,
        }
    }
}

pub fn offered<'a>(
    messages: impl Iterator<Item = &'a MessageView>,
    first: Option<&str>,
) -> Result<Vec<Carried>> {
    let files = messages.filter_map(|message| message.file.as_ref());
    let wanted = in_turn(files.filter(|file| is_offered(file)), first);
    let own = wanted.iter().filter(|file| file.node.is_none());
    let own = chat::blobs(own.map(|file| file.address.clone()).collect())?;
    let linked = wanted.iter().filter_map(|file| {
        Some(Carried::Linked {
            address: file.address.clone(),
            node: file.node.clone()?,
        })
    });
    Ok(own.into_iter().map(Carried::Own).chain(linked).collect())
}

fn is_offered(file: &FileView) -> bool {
    file.node.is_none() || file.is_picture() || file.media_type == "application/pdf"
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
            let ways = if file.node.is_none() && file.is_picture() {
                2
            } else {
                1
            };
            let fits = room >= ways;
            room = room.saturating_sub(ways);
            fits
        })
        .collect()
}

pub fn mark_ready<'a>(messages: impl Iterator<Item = &'a mut MessageView>, carried: &[Carried]) {
    for file in messages.filter_map(|message| message.file.as_mut()) {
        file.ready = carried.iter().any(|one| one.address() == file.address);
    }
}

pub fn with_files(answer: Answer, carried: &[Carried]) -> Answer {
    carried.iter().fold(answer, |answer, one| {
        let (picture, download) = (
            format!("i:{}", one.address()),
            format!("d:{}", one.address()),
        );
        match one {
            Carried::Linked { node, .. } => {
                answer.drive_file(&picture, node, Presentation::Thumbnail)
            }
            Carried::Own(blob) if blob.media_type.starts_with("image/") => answer
                .file(&download, blob, Presentation::Download)
                .file(&picture, blob, Presentation::Thumbnail),
            Carried::Own(blob) => answer.file(&download, blob, Presentation::Download),
        }
    })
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
            node: None,
            way: String::new(),
            hidden: false,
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
