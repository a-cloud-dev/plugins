mod albums;
mod asking;
#[cfg(test)]
mod asking_tests;
mod atlas;
mod comparing;
mod consent;
mod content;
mod correcting;
mod days;
mod eyes;
mod finding;
mod fold;
mod following;
mod gallery;
mod glance;
mod grouping;
mod indexing;
mod kinds;
mod knowledge;
mod likeness;
mod looking;
#[cfg(test)]
mod looking_tests;
mod marks;
mod movie;
mod narrowing;
mod nightly;
mod open;
mod parts;
mod people;
mod previews;
mod reading;
mod rights;
mod roaming;
mod ruling;
mod seeking;
mod shelf;
mod shutting;
mod sight;
mod sources;
mod storing;
mod tables;
mod timeline;
mod twins;
mod walking;

pub use albums::{AlbumRow, Folder};
pub use atlas::Town;
pub use correcting::Corrected;
pub use finding::Hint;
pub use marks::Picture;
pub use narrowing::Around;
pub use people::{Alike, Known, People, PersonRow};
pub use rights::{Party, Role, Shared};
pub use roaming::{Frame, Map, Spot};
pub use sight::Named;
pub use sources::Place;
pub use storing::Stored;
pub use tables::{
    Album, Apart, Audit, Consent, Face, Kept, Looked, Parted, Photo, Sight, Someone, Source, Walk,
    Within,
};
pub use timeline::{Cell, Lens, Timeline, Work};
pub use twins::{Duplicates, Tidied, Twin, Twins};

const WORK: &str = "work";
const FACES: &str = "faces";

#[acloud::pages(with = [crate::shelf::handlers, crate::gallery::handlers, crate::storing::handlers, crate::finding::handlers, crate::twins::handlers, crate::correcting::handlers, crate::roaming::handlers])]
mod screens {
    use acloud::pages::{Answer, data, done, redirect};
    use acloud::prelude::*;

    use crate::sight::{self, InSight, Seen};
    use crate::timeline::{self, Lens};
    use crate::{WORK, finding, following, marks, narrowing, parts, previews, roaming, sources};

    #[data]
    struct Folder {
        folder: String,
    }

    #[data]
    struct Sight {
        start: i64,
        most: i64,
        lens: Lens,
        album: Option<i64>,
        someone: Option<i64>,
        folder: Option<i64>,
        query: Option<String>,
        whole: Vec<i64>,
        w: Option<String>,
    }

    #[data]
    struct Range {
        lens: Lens,
        album: Option<i64>,
        someone: Option<i64>,
        folder: Option<i64>,
        query: Option<String>,
        from: i64,
        to: i64,
    }

    #[data]
    struct Chosen {
        ids: Vec<i64>,
    }

    #[data]
    struct Marked {
        ids: Vec<i64>,
        on: bool,
    }

    #[get("/", read_only)]
    fn all(seen: Query<Seen>) -> Result<Answer> {
        seen.on("/".to_owned(), |view| timeline::screen(Lens::All, view))
    }

    #[get("/favourites", read_only)]
    fn favourites(seen: Query<Seen>) -> Result<Answer> {
        seen.on("/favourites".to_owned(), |view| {
            timeline::screen(Lens::Favourites, view)
        })
    }

    #[get("/archive", read_only)]
    fn archive(seen: Query<Seen>) -> Result<Answer> {
        seen.on("/archive".to_owned(), |view| {
            timeline::screen(Lens::Archive, view)
        })
    }

    #[get("/memories", read_only)]
    fn memories(seen: Query<Seen>) -> Result<Answer> {
        seen.on("/memories".to_owned(), |view| {
            timeline::screen(Lens::Memories, view)
        })
    }

    #[get("/photos/{id}", read_only)]
    fn photo(id: i64) -> Result<Answer> {
        data(&marks::details(id)?)
    }

    #[post("/photos/{id}/check")]
    fn check(id: i64) -> Result<Answer> {
        following::check(id)?;
        Ok(done())
    }

    #[post("/photos/{id}/preview")]
    fn preview(id: i64) -> Result<Answer> {
        for picture in acloud::pages::files().iter().take(1) {
            previews::take(id, picture)?;
        }
        Ok(done())
    }

    #[post("/sight")]
    fn sight(sight: Json<Sight>) -> Result<Answer> {
        let Sight {
            start,
            most,
            lens,
            album,
            someone,
            folder,
            query,
            whole,
            w,
        } = sight.0;
        let seen = Seen { w };
        let album = album.filter(|_| lens == Lens::Album);
        sight::look(
            seen.view(),
            &InSight {
                start,
                most,
                whole,
                album,
            },
        )?;
        let area = query.as_deref().and_then(roaming::area_of);
        let address = match (lens, album.or(someone).or(folder)) {
            (Lens::Area, _) => area.map_or("/map".to_owned(), roaming::address),
            (Lens::Search, _) => finding::address(&query.unwrap_or_default()),
            (Lens::Folder, Some(id)) => format!("/folders/{id}"),
            (Lens::Person, Some(id)) => format!("/people/{id}"),
            (Lens::Album, Some(id)) => format!("/albums/{id}"),
            (Lens::Favourites, _) => "/favourites".to_owned(),
            (Lens::Archive, _) => "/archive".to_owned(),
            (Lens::Memories, _) => "/memories".to_owned(),
            (Lens::All | Lens::Album | Lens::Person | Lens::Folder, _) => "/".to_owned(),
        };
        Ok(redirect(seen.added_to(address)))
    }

    #[post("/range", read_only)]
    fn range(range: Json<Range>) -> Result<Answer> {
        let Range {
            lens,
            album,
            someone,
            folder,
            query,
            from,
            to,
        } = range.0;
        data(&match album {
            Some(id) => timeline::album_range(id, from, to)?,
            None => {
                let reach = sources::reach()?;
                let words = query.unwrap_or_default();
                let view = timeline::view(lens, someone.or(folder), &words, &reach)?;
                narrowing::range(&view, &reach.lost, from, to)?
            }
        })
    }

    #[post("/named", read_only)]
    fn named(chosen: Json<Chosen>) -> Result<Answer> {
        data(&sight::named(&chosen.ids, &sources::reach()?.lost)?)
    }

    #[post("/folders")]
    fn add(folder: Json<Folder>) -> Result<Answer> {
        let id = sources::add(&folder.folder)?;
        parts::tell(WORK, "")?;
        Ok(redirect(format!("/folders/{id}")))
    }

    #[delete("/folders/{id}")]
    fn remove(id: i64) -> Result<Answer> {
        sources::remove(id)?;
        Ok(redirect("/"))
    }

    #[post("/favourite")]
    fn favourite(marked: Json<Marked>) -> Result<Answer> {
        let Marked { ids, on } = marked.0;
        marks::favourite(ids, on)?;
        Ok(done())
    }

    #[post("/hide")]
    fn hide(marked: Json<Marked>) -> Result<Answer> {
        let Marked { ids, on } = marked.0;
        marks::archive(ids, on)?;
        Ok(done())
    }
}

#[acloud::search_source]
fn everything(after: Option<String>, limit: u32) -> acloud::Result<acloud::search::Batch> {
    seeking::everything(after, limit)
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::farewell::Farewell;
    use acloud::files::Node;
    use acloud::prelude::*;

    use crate::{following, sources};

    #[on(platform::FILE_CHANGED)]
    fn changed(node: Node) -> Result<()> {
        following::changed(&node)
    }

    #[on(platform::FILE_REMOVED)]
    fn removed(node: Node) -> Result<()> {
        following::removed(&node)
    }

    #[on(platform::FOLDER_WITHDRAWN)]
    fn withdrawn(node: Node) -> Result<()> {
        sources::withdrawn(node.id())
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(gone: Farewell) -> Result<()> {
        sources::person_gone(&gone)
    }
}
