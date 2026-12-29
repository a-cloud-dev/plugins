mod content;
mod days;
mod following;
mod indexing;
mod kinds;
mod marks;
mod movie;
mod reading;
mod sources;
mod tables;
mod timeline;
mod walking;

pub use marks::Picture;
pub use sources::Place;
pub use tables::{Photo, Sight, Source, Walk, Within};
pub use timeline::{Cell, Lens, Timeline, Work};

const WORK: &str = "work";

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, done, redirect};
    use acloud::prelude::*;

    use crate::timeline::{self, Lens};
    use crate::{WORK, marks, parts, sources};

    #[data]
    struct Folder {
        folder: String,
    }

    #[data]
    struct Sight {
        start: i64,
        most: i64,
        lens: Lens,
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

    #[get("/photos/{id}", read_only)]
    fn photo(id: i64) -> Result<Answer> {
        marks::screen(id)
    }

    #[post("/sight")]
    fn sight(sight: Json<Sight>) -> Result<Answer> {
        sources::forget_lost()?;
        timeline::look(sight.start, sight.most)?;
        Ok(redirect(match sight.lens {
            Lens::All => "/",
            Lens::Favourites => "/favourites",
            Lens::Archive => "/archive",
        }))
    }

    #[post("/folders")]
    fn add(folder: Json<Folder>) -> Result<Answer> {
        sources::add(&folder.folder)?;
        parts::tell(WORK, "")?;
        Ok(redirect("/"))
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

#[acloud::service]
mod parts {
    use std::time::Duration;

    use acloud::prelude::*;
    use acloud::service::News;

    use crate::{WORK, indexing, walking};

    const PAUSE: Duration = Duration::from_secs(5);

    #[step]
    fn walk_on() -> Result<bool> {
        walking::go_on()
    }

    #[step]
    fn claim() -> Result<Vec<i64>> {
        indexing::claim()
    }

    #[step]
    fn read(id: i64) -> Result<()> {
        indexing::read(id)
    }

    async fn work(news: &News) -> Result<()> {
        while !news.is_ending() && walk_on().await? {}
        loop {
            let ids = claim().await?;
            if ids.is_empty() || news.is_ending() {
                return Ok(());
            }
            for id in ids {
                if let Err(error) = read(id).await {
                    acloud::log::warn!("a picture could not be read: {error}");
                }
            }
        }
    }

    #[worker]
    async fn reader(mut news: News) -> Result<()> {
        news.listen(WORK)?;
        while news.next(PAUSE).await? {
            work(&news).await?;
        }
        Ok(())
    }
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::files::Node;
    use acloud::prelude::*;

    use crate::{following, marks, sources};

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
    fn person_removed(person: String) -> Result<()> {
        marks::person_gone(&person)
    }
}
