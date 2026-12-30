mod model;
mod names;
mod start;
mod work;

pub use model::{Opened, Picture, Place};
pub use start::{Recent, Start};
pub use work::{Added, Editor, Outcome, Saved};

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, data, done, redirect};
    use acloud::prelude::*;

    use crate::{model, start, work};

    #[data]
    struct Wanted {
        words: Option<String>,
    }

    #[data]
    struct Chosen {
        file: String,
    }

    #[data]
    struct New {
        name: String,
        folder: Option<String>,
    }

    #[data]
    struct Version {
        version: String,
        kept: Option<u64>,
    }

    #[data]
    struct Target {
        folder: Option<String>,
    }

    #[data]
    struct Key {
        key: String,
    }

    #[data]
    struct Pin {
        pinned: bool,
    }

    #[get("/", read_only)]
    fn home(wanted: Query<Wanted>) -> Result<Answer> {
        start::screen(wanted.words.as_deref().unwrap_or_default(), false)
    }

    #[get("/pinned", read_only)]
    fn pinned(wanted: Query<Wanted>) -> Result<Answer> {
        start::screen(wanted.words.as_deref().unwrap_or_default(), true)
    }

    #[post("/new")]
    fn new(new: Json<New>) -> Result<Answer> {
        let New { name, folder } = new.0;
        data(&work::create(&name, folder)?.id)
    }

    #[post("/open")]
    fn open(chosen: Json<Chosen>) -> Result<Answer> {
        let entry = work::openable(&chosen.file)?;
        model::remember(&entry)?;
        Ok(redirect(format!("/edit/{}", entry.id)))
    }

    #[post("/bring")]
    fn bring(target: Json<Target>) -> Result<Answer> {
        data(&work::bring(target.0.folder)?.id)
    }

    #[get("/edit/{file}", read_only)]
    fn edit(file: String) -> Result<Answer> {
        work::screen(&file, None)
    }

    #[get("/edit/{file}/with/{other}", read_only)]
    fn edit_with(file: String, other: String) -> Result<Answer> {
        work::screen(&file, Some(&other))
    }

    #[post("/edit/{file}/seen")]
    fn seen(file: String) -> Result<Answer> {
        model::remember(&work::openable(&file)?)?;
        Ok(done())
    }

    #[post("/edit/{file}/save")]
    fn save(file: String, version: Json<Version>) -> Result<Answer> {
        data(&work::save(&file, &version.version, version.kept)?)
    }

    #[post("/edit/{file}/pictures")]
    fn keep_picture(file: String, key: Json<Key>) -> Result<Answer> {
        work::keep_picture(&file, &key.key)?;
        Ok(done())
    }

    #[post("/recent/{file}/pin")]
    fn pin(file: String, pin: Json<Pin>) -> Result<Answer> {
        model::pin(&file, pin.pinned)?;
        Ok(done())
    }

    #[delete("/recent/{file}")]
    fn forget(file: String) -> Result<Answer> {
        model::forget(&file)?;
        Ok(done())
    }
}

#[acloud::jobs]
mod nightly {
    use acloud::prelude::*;

    use crate::model;

    #[job(daily = "03:20")]
    fn tidy() -> Result<()> {
        model::drop_old_pictures()
    }
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::files::Node;
    use acloud::prelude::*;

    use crate::model;

    #[on(platform::FILE_REMOVED)]
    fn removed(node: Node) -> Result<()> {
        model::file_gone(node.id())
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        model::person_gone(&person)
    }
}
