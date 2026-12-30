use acloud::prelude::*;

use crate::context::Caller;
use crate::live;
use crate::messages::{Around, MessageView, shown};
use crate::messenger::{self as chat, Order, Span};
use crate::room::{Place, brief};

const PER_PAGE: i64 = 50;
const MOST_SKIPPED: i64 = 100_000;
const LONGEST_WORDS: usize = 200;

#[data]
pub struct FolderLine {
    pub id: Id,
    pub name: String,
    pub count: i64,
}

#[data]
pub struct FilesView {
    pub folder: Option<Id>,
    pub folders: Vec<FolderLine>,
    pub messages: Vec<MessageView>,
    pub sort: String,
    pub down: bool,
    pub skip: i64,
    pub total: i64,
    pub partly: bool,
}

pub fn view(caller: &Caller, room: &str, place: &Place) -> Result<FilesView> {
    let sort = place.sort.as_deref().unwrap_or("when");
    if !matches!(sort, "name" | "by" | "when" | "size") {
        return Err(Error::invalid("problem.state"));
    }
    let folders: Vec<FolderLine> = chat::folders(caller, room)?
        .into_iter()
        .map(|(id, name, count)| FolderLine { id, name, count })
        .collect();
    let folder = place
        .folder
        .filter(|id| folders.iter().any(|folder| folder.id == *id));
    let down = place.down.unwrap_or(sort == "when");
    let order = Order { by: sort, down };
    let from = |skip| {
        let limit = PER_PAGE;
        chat::filed(caller, room, folder, &order, &Span { skip, limit })
    };
    let mut skip = place.skip.unwrap_or_default().clamp(0, MOST_SKIPPED);
    let mut found = from(skip)?;
    if found.entries.is_empty() && skip > 0 {
        skip = 0;
        found = from(skip)?;
    }
    let around = Around {
        me: caller.id.clone(),
        ..Around::default()
    };
    Ok(FilesView {
        folder,
        folders,
        messages: found
            .entries
            .into_iter()
            .map(|entry| shown(brief(entry, LONGEST_WORDS), &around))
            .collect(),
        sort: sort.to_owned(),
        down,
        skip,
        total: found.total,
        partly: found.is_part,
    })
}

fn told(room: &str) -> Result<()> {
    live::room_changed(room)
}

#[acloud::pages(part)]
pub mod sorted {
    use acloud::pages::{Answer, data, done};
    use acloud::prelude::*;

    use super::told;
    use crate::context::caller;
    use crate::messenger as chat;
    use crate::shelves::named;

    #[data]
    struct Named {
        name: String,
    }

    #[data]
    struct Moved {
        events: Vec<String>,
        folder: Option<Id>,
    }

    #[post("/c/{room}/folders")]
    fn add_folder(room: String, wanted: Json<Named>) -> Result<Answer> {
        let id = chat::add_folder(&caller()?, &room, &named(&wanted.name)?)?;
        told(&room)?;
        data(&id)
    }

    #[post("/c/{room}/folders/{id}")]
    fn rename_folder(room: String, id: Id, wanted: Json<Named>) -> Result<Answer> {
        chat::rename_folder(&caller()?, &room, id, &named(&wanted.name)?)?;
        told(&room)?;
        Ok(done())
    }

    #[delete("/c/{room}/folders/{id}")]
    fn remove_folder(room: String, id: Id) -> Result<Answer> {
        chat::remove_folder(&caller()?, &room, id)?;
        told(&room)?;
        Ok(done())
    }

    #[post("/c/{room}/filed")]
    fn put_away(room: String, moved: Json<Moved>) -> Result<Answer> {
        chat::put_away(&caller()?, &room, &moved.events, moved.folder)?;
        told(&room)?;
        Ok(done())
    }
}
