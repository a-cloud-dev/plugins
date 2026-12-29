mod folded;
mod model;
mod parts;
pub mod pdf;
mod queue;
pub mod reading;
mod recital;
mod shelf;
mod source;

pub use model::{Document, Label, Paper, Place, Sheet, Source, Tagged, View};
pub use shelf::Shelf;

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, data, done};
    use acloud::prelude::*;

    use crate::shelf::{self, Fields, Wanted};
    use crate::source;

    #[data]
    struct Chosen {
        folder: String,
    }

    #[data]
    struct Change {
        ids: Vec<i64>,
        fields: Fields,
    }

    #[data]
    struct Tagging {
        ids: Vec<i64>,
        tag: String,
        on: bool,
    }

    #[data]
    struct Name {
        name: String,
    }

    #[data]
    struct NewView {
        name: String,
        wanted: Wanted,
    }

    #[get("/")]
    fn home(wanted: Query<Wanted>) -> Result<Answer> {
        shelf::screen(wanted.0)
    }

    #[data]
    struct Part {
        from: Option<i64>,
    }

    #[get("/documents/{id}/text", read_only)]
    fn text(id: Id, part: Query<Part>) -> Result<Answer> {
        data(&shelf::text(id.get(), part.from.unwrap_or_default())?)
    }

    #[post("/folders")]
    fn add_folder(chosen: Json<Chosen>) -> Result<Answer> {
        data(&source::add(&chosen.folder)?)
    }

    #[delete("/folders/{id}")]
    fn drop_folder(id: Id) -> Result<Answer> {
        source::drop_source(id.get(), &me()?.id)?;
        Ok(done())
    }

    #[post("/fields")]
    fn set_fields(change: Json<Change>) -> Result<Answer> {
        shelf::set_fields(&change.ids, &change.fields)?;
        Ok(done())
    }

    #[post("/tags")]
    fn tag(tagging: Json<Tagging>) -> Result<Answer> {
        shelf::tag(&tagging.ids, &tagging.tag, tagging.on)?;
        Ok(done())
    }

    #[put("/labels/{id}")]
    fn change_label(id: Id, name: Json<Name>) -> Result<Answer> {
        shelf::change_label(id.get(), &name.name)?;
        Ok(done())
    }

    #[delete("/labels/{id}")]
    fn drop_label(id: Id) -> Result<Answer> {
        shelf::drop_label(id.get())?;
        Ok(done())
    }

    #[post("/views")]
    fn keep_view(view: Json<NewView>) -> Result<Answer> {
        let NewView { name, wanted } = view.0;
        shelf::keep_view(&name, wanted)?;
        Ok(done())
    }

    #[delete("/views/{id}")]
    fn drop_view(id: Id) -> Result<Answer> {
        shelf::drop_view(id.get())?;
        Ok(done())
    }
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::files::Node;
    use acloud::prelude::*;

    use crate::source;

    #[on(platform::FILE_CHANGED)]
    fn changed(node: Node) -> Result<()> {
        source::changed(&node)
    }

    #[on(platform::FILE_REMOVED)]
    fn removed(node: Node) -> Result<()> {
        source::removed(&node)
    }

    #[on(platform::FOLDER_WITHDRAWN)]
    fn withdrawn(node: Node) -> Result<()> {
        source::withdrawn(&node)
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        source::person_gone(&person)
    }
}
