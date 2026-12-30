mod albums;
mod consent;
mod content;
mod days;
mod eyes;
mod following;
mod gallery;
mod glance;
mod grouping;
mod indexing;
mod kinds;
mod knowledge;
mod looking;
#[cfg(test)]
mod looking_tests;
mod marks;
mod movie;
mod open;
mod parts;
mod people;
mod previews;
mod reading;
mod rights;
mod shelf;
mod sight;
mod sources;
mod storing;
mod tables;
mod timeline;
mod walking;

pub use albums::{AlbumRow, Folder};
pub use marks::Picture;
pub use people::{Alike, Known, People, PersonRow};
pub use rights::{Party, Role, Shared};
pub use sight::Named;
pub use sources::Place;
pub use storing::Stored;
pub use tables::{
    Album, Apart, Consent, Face, Kept, Knowledge, Looked, Photo, Sight, Someone, Source, Walk,
    Within,
};
pub use timeline::{Cell, Lens, Timeline, Work};

const WORK: &str = "work";
const FACES: &str = "faces";

#[acloud::pages(with = [crate::shelf::handlers, crate::gallery::handlers, crate::storing::handlers])]
mod screens {
    use acloud::pages::{Answer, data, done, redirect};
    use acloud::prelude::*;

    use crate::sight::{self, InSight};
    use crate::timeline::{self, Lens};
    use crate::{WORK, marks, parts, previews, sources};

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
        whole: Vec<i64>,
    }

    #[data]
    struct Range {
        lens: Lens,
        album: Option<i64>,
        someone: Option<i64>,
        folder: Option<i64>,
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
    fn all() -> Result<Answer> {
        timeline::screen(Lens::All)
    }

    #[get("/favourites", read_only)]
    fn favourites() -> Result<Answer> {
        timeline::screen(Lens::Favourites)
    }

    #[get("/archive", read_only)]
    fn archive() -> Result<Answer> {
        timeline::screen(Lens::Archive)
    }

    #[get("/memories", read_only)]
    fn memories() -> Result<Answer> {
        timeline::screen(Lens::Memories)
    }

    #[get("/photos/{id}", read_only)]
    fn photo(id: i64) -> Result<Answer> {
        data(&marks::details(id)?)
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
            whole,
        } = sight.0;
        sources::forget_lost()?;
        let album = album.filter(|_| lens == Lens::Album);
        sight::look(&InSight {
            start,
            most,
            whole,
            album,
        })?;
        Ok(match (lens, album.or(someone).or(folder)) {
            (Lens::Folder, Some(id)) => redirect(format!("/folders/{id}")),
            (Lens::Person, Some(id)) => redirect(format!("/people/{id}")),
            (Lens::Album, Some(id)) => redirect(format!("/albums/{id}")),
            (Lens::Favourites, _) => redirect("/favourites"),
            (Lens::Archive, _) => redirect("/archive"),
            (Lens::Memories, _) => redirect("/memories"),
            (Lens::All | Lens::Album | Lens::Person | Lens::Folder, _) => redirect("/"),
        })
    }

    #[post("/range", read_only)]
    fn range(range: Json<Range>) -> Result<Answer> {
        let Range {
            lens,
            album,
            someone,
            folder,
            from,
            to,
        } = range.0;
        data(&match album {
            Some(id) => timeline::album_range(id, from, to)?,
            None => timeline::range((lens, someone.or(folder)), from, to)?,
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
