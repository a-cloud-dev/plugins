mod content;
mod days;
mod following;
mod glance;
mod indexing;
mod kinds;
mod marks;
mod movie;
mod reading;
mod sight;
mod sources;
mod tables;
mod timeline;
mod walking;

pub use marks::Picture;
pub use sight::Named;
pub use sources::Place;
pub use tables::{Photo, Sight, Source, Walk, Within};
pub use timeline::{Cell, Lens, Timeline, Work};

const WORK: &str = "work";

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, data, done, redirect};
    use acloud::prelude::*;

    use crate::sight::{self, InSight};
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
        whole: Vec<i64>,
    }

    #[data]
    struct Range {
        lens: Lens,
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

    #[get("/photos/{id}", read_only)]
    fn photo(id: i64) -> Result<Answer> {
        data(&marks::details(id)?)
    }

    #[post("/sight")]
    fn sight(sight: Json<Sight>) -> Result<Answer> {
        let Sight {
            start,
            most,
            lens,
            whole,
        } = sight.0;
        sources::forget_lost()?;
        sight::look(&InSight { start, most, whole })?;
        Ok(redirect(match lens {
            Lens::All => "/",
            Lens::Favourites => "/favourites",
            Lens::Archive => "/archive",
        }))
    }

    #[post("/range", read_only)]
    fn range(range: Json<Range>) -> Result<Answer> {
        let Range { lens, from, to } = range.0;
        data(&timeline::range(lens, from, to)?)
    }

    #[post("/named", read_only)]
    fn named(chosen: Json<Chosen>) -> Result<Answer> {
        data(&sight::named(&chosen.ids, &sources::reach()?.lost)?)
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

    const ROUNDS_BETWEEN_NEWS: u32 = 10;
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
    fn read(id: i64) -> Result<bool> {
        indexing::read(id)
    }

    #[step]
    fn glance(id: i64) -> Result<()> {
        indexing::glance(id)
    }

    #[step]
    fn announce(ids: Vec<i64>) -> Result<()> {
        indexing::tell(ids)
    }

    async fn look_at(id: i64) {
        let seen = match read(id).await {
            Ok(true) => glance(id).await,
            Ok(false) => Ok(()),
            Err(error) => Err(error),
        };
        if let Err(error) = seen {
            acloud::log::warn!("a picture could not be read: {error}");
        }
    }

    async fn work(news: &News) -> Result<()> {
        let mut untold = Vec::new();
        for round in 0_u32.. {
            let is_walking = walk_on().await?;
            let ids = claim().await?;
            let is_last = (ids.is_empty() && !is_walking) || news.is_ending();
            if !untold.is_empty() && (is_last || round % ROUNDS_BETWEEN_NEWS == 1) {
                announce(std::mem::take(&mut untold)).await?;
            }
            if is_last {
                break;
            }
            for id in ids.clone() {
                look_at(id).await;
            }
            untold.extend(ids);
        }
        Ok(())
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
