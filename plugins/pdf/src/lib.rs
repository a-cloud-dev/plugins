mod habits;
mod model;
mod names;
mod stamps;
mod start;
mod work;

pub use habits::Habit;
pub use model::{Opened, Place, Signature};
pub use stamps::{OwnStamp, Stamp};
pub use start::{Recent, Start};
pub use work::{Added, Editor, Outcome, Saved};

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, data, done, redirect};
    use acloud::prelude::*;

    use crate::stamps::OwnStamp;
    use crate::{habits, model, stamps, start, work};

    #[data]
    struct Wanted {
        words: Option<String>,
    }

    #[data]
    struct Chosen {
        file: String,
    }

    #[data]
    struct Version {
        version: String,
    }

    #[data]
    struct Stopped {
        page: i32,
    }

    #[data]
    struct Copy {
        folder: Option<String>,
    }

    #[data]
    struct Export {
        folder: Option<String>,
        names: Vec<String>,
    }

    #[data]
    struct Drawn {
        drawing: Option<String>,
    }

    #[data]
    struct Habit {
        kind: String,
        settings: String,
    }

    #[data]
    struct Named {
        name: String,
    }

    #[data]
    struct Pin {
        pinned: bool,
    }

    #[get("/", read_only)]
    fn home(wanted: Query<Wanted>) -> Result<Answer> {
        start::screen(wanted.words.as_deref().unwrap_or_default())
    }

    #[post("/open")]
    fn open(chosen: Json<Chosen>) -> Result<Answer> {
        let entry = work::openable(&chosen.file)?;
        model::remember(&entry)?;
        Ok(redirect(format!("/edit/{}", entry.id)))
    }

    #[post("/bring")]
    fn bring(place: Json<Copy>) -> Result<Answer> {
        data(&work::bring(place.0.folder)?.id)
    }

    #[get("/edit/{file}", read_only)]
    fn edit(file: String) -> Result<Answer> {
        work::screen(&file, None)
    }

    #[get("/edit/{file}/with/{other}", read_only)]
    fn edit_with(file: String, other: String) -> Result<Answer> {
        work::screen(&file, Some(&other))
    }

    #[post("/signature")]
    fn signature(drawn: Json<Drawn>) -> Result<Answer> {
        work::keep_signature(drawn.drawing.as_deref())?;
        Ok(done())
    }

    #[post("/habits")]
    fn keep_habit(habit: Json<Habit>) -> Result<Answer> {
        habits::keep(&habit.kind, &habit.settings)?;
        Ok(done())
    }

    #[post("/stamps")]
    fn keep_stamp(stamp: Json<OwnStamp>) -> Result<Answer> {
        stamps::keep(stamp.0)?;
        Ok(done())
    }

    #[post("/stamps/forget")]
    fn forget_stamp(stamp: Json<Named>) -> Result<Answer> {
        stamps::forget(&stamp.name)?;
        Ok(done())
    }

    #[post("/edit/{file}/seen")]
    fn seen(file: String) -> Result<Answer> {
        model::remember(&work::openable(&file)?)?;
        Ok(done())
    }

    #[post("/edit/{file}/place")]
    fn place(file: String, stopped: Json<Stopped>) -> Result<Answer> {
        work::keep_page(&file, stopped.page)?;
        Ok(done())
    }

    #[post("/edit/{file}/save")]
    fn save(file: String, version: Json<Version>) -> Result<Answer> {
        data(&work::save(&file, &version.version)?)
    }

    #[post("/edit/{file}/export")]
    fn export(file: String, export: Json<Export>) -> Result<Answer> {
        let Export { folder, names } = export.0;
        data(&work::export(&file, &names, folder)?)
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

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::files::Node;
    use acloud::prelude::*;

    use crate::{habits, model, stamps};

    #[on(platform::FILE_REMOVED)]
    fn removed(node: Node) -> Result<()> {
        model::file_gone(node.id())
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        habits::person_gone(&person)?;
        stamps::person_gone(&person)?;
        model::person_gone(&person)
    }
}
