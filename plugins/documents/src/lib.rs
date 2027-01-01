mod address;
mod archive;
#[cfg(feature = "assistants")]
mod assistant;
mod bind;
mod due;
mod export;
mod filing;
mod history;
mod inbox;
mod languages;
mod model;
mod notes;
mod notices;
mod nudge;
mod order;
mod own;
mod parts;
mod pieces;
mod programs;
mod queue;
mod recital;
mod rules;
mod search;
mod shelf;
mod source;

pub use documents_reader::{facts, folded, format, opened, pack, pdf, reading};

pub use bind::Binder;
pub use model::{
    Archive, Bundle, Deadline, Desk, Document, Filing, Followed, Label, Link, Listener, Marks,
    Note, Paper, Place, Rule, Sheet, Slot, Source, Story, Tagged, Telling, Value, View,
};
pub use shelf::{Pointed, Shelf};

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, data, done};
    use acloud::prelude::*;

    use crate::archive;
    use crate::bind;
    use crate::due;
    use crate::export;
    use crate::filing::{self, NewFiling, Trying};
    use crate::inbox;
    use crate::languages;
    use crate::notes;
    use crate::own::{self, NewField};
    use crate::queue;
    use crate::rules::{self, NewWorkflow};
    use crate::search;
    use crate::shelf::{self, Shape, Wanted};
    use crate::source;

    #[data]
    struct Chosen {
        folder: String,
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

    #[get("/documents/{id}/alike", read_only)]
    fn alike(id: Id) -> Result<Answer> {
        data(&search::alike::alike(id.get())?)
    }

    #[data]
    struct Typed {
        words: String,
        language: String,
    }

    #[get("/suggested", read_only)]
    fn suggested(typed: Query<Typed>) -> Result<Answer> {
        data(&search::suggested(&typed.words, typed.language == "de")?)
    }

    #[post("/folders")]
    fn add_folder(chosen: Json<Chosen>) -> Result<Answer> {
        data(&source::add(&chosen.folder)?)
    }

    #[post("/reach")]
    fn read_all_mine() -> Result<Answer> {
        source::begin().map(|()| done())
    }

    #[delete("/folders/{id}")]
    fn drop_folder(id: Id) -> Result<Answer> {
        source::take_out(id.get(), &me()?.id).map(|()| done())
    }

    #[post("/fields")]
    fn set_fields(change: Json<shelf::Change>) -> Result<Answer> {
        let past = shelf::keep_past(&change.ids, change.fields.is_clearing())?;
        shelf::set_fields(&change.ids, &change.fields)?;
        shelf::changed(past)
    }

    #[data]
    struct Ids {
        ids: Vec<i64>,
    }

    #[data]
    struct Together {
        ids: String,
    }

    #[get("/pages")]
    fn bind_pages(together: Query<Together>) -> Result<Answer> {
        bind::screen(&together.ids)
    }

    #[post("/pages")]
    fn save_pages(plan: Json<bind::Plan>) -> Result<Answer> {
        data(&bind::save(&plan)?)
    }

    #[post("/documents/{id}/unlocked")]
    fn unlock(id: Id, asked: Json<bind::Unlocking>) -> Result<Answer> {
        data(&bind::unlock(id.get(), &asked)?)
    }

    #[put("/archive")]
    fn switch_archive(wanted: Json<archive::Switch>) -> Result<Answer> {
        archive::switch(&wanted).map(|()| done())
    }

    #[post("/documents/{id}/archived")]
    fn give_number(id: Id, wanted: Json<archive::Numbering>) -> Result<Answer> {
        data(&archive::give_as(id.get(), &wanted)?)
    }

    #[post("/notes")]
    fn add_note(new: Json<notes::New>) -> Result<Answer> {
        shelf::changed(notes::add(&new)?)
    }

    #[put("/notes/{id}")]
    fn change_note(id: Id, new: Json<notes::Words>) -> Result<Answer> {
        notes::change(id.get(), &new.text).map(|()| done())
    }

    #[get("/documents/{id}/story", read_only)]
    fn story(id: Id) -> Result<Answer> {
        data(&notes::known(id.get())?)
    }

    #[post("/deadlines")]
    fn set_deadline(wanted: Json<due::Setting>) -> Result<Answer> {
        shelf::changed(due::set(&wanted)?)
    }

    #[get("/exports")]
    fn export(wanted: Query<export::Export>) -> Result<Answer> {
        export::give(&wanted)
    }

    #[post("/exports/parts")]
    fn gather_export(wanted: Json<export::Export>) -> Result<Answer> {
        data(&export::gather(&wanted)?)
    }

    #[get("/exports/size", read_only)]
    fn weigh_export(wanted: Query<export::Export>) -> Result<Answer> {
        data(&export::weigh(&wanted)?)
    }

    #[post("/away")]
    fn take_away(aside: Json<shelf::Away>) -> Result<Answer> {
        shelf::set_away(&aside.ids, aside.on).map(|()| done())
    }

    #[post("/confirmed")]
    fn confirm(chosen: Json<Ids>) -> Result<Answer> {
        shelf::confirm(&chosen.ids).map(|()| done())
    }

    #[post("/undone/{id}")]
    fn undo(id: Id) -> Result<Answer> {
        shelf::bring_past(id.get()).map(|()| done())
    }

    #[post("/again")]
    fn read_again(chosen: Json<Ids>) -> Result<Answer> {
        queue::read_again(&chosen.ids).map(|()| done())
    }

    #[post("/languages")]
    fn read_in_languages() -> Result<Answer> {
        languages::read_again().map(|()| done())
    }

    #[post("/reopened")]
    fn reopen(chosen: Json<Ids>) -> Result<Answer> {
        inbox::reopen(&chosen.ids).map(|()| done())
    }

    #[data]
    struct Aside {
        ids: Option<Vec<i64>>,
        on: bool,
    }

    #[post("/aside")]
    fn set_aside(aside: Json<Aside>) -> Result<Answer> {
        let Aside { ids, on } = aside.0;
        inbox::set_aside(ids, on).map(|_| done())
    }

    #[post("/desk")]
    fn choose_desk(chosen: Json<Chosen>) -> Result<Answer> {
        data(&inbox::choose(&chosen.folder)?)
    }

    #[post("/filing")]
    fn keep_filing(new: Json<NewFiling>) -> Result<Answer> {
        filing::keep_new(&new).map(|()| done())
    }

    #[get("/filing/folder", read_only)]
    fn name_folder(chosen: Query<Chosen>) -> Result<Answer> {
        data(&filing::name_of(&chosen.folder)?)
    }

    #[delete("/filing")]
    fn stop_filing() -> Result<Answer> {
        filing::stop().map(|()| done())
    }

    #[get("/filing/tried", read_only)]
    fn try_filing(trying: Query<Trying>) -> Result<Answer> {
        data(&filing::tried_with(&trying)?)
    }

    #[data]
    struct Desktop {
        tags: bool,
    }

    #[put("/desk")]
    fn change_desk(change: Json<Desktop>) -> Result<Answer> {
        inbox::change(change.tags).map(|()| done())
    }

    #[post("/brought")]
    fn bring() -> Result<Answer> {
        data(&inbox::bring()?)
    }

    #[post("/rules")]
    fn add_rule(rule: Json<NewWorkflow>) -> Result<Answer> {
        rules::keep(None, &rule).map(|()| done())
    }

    #[put("/rules/{id}")]
    fn change_rule(id: Id, rule: Json<NewWorkflow>) -> Result<Answer> {
        rules::keep(Some(id.get()), &rule).map(|()| done())
    }

    #[get("/rules/tried", read_only)]
    fn try_rule(wanted: Query<Wanted>) -> Result<Answer> {
        data(&shelf::count(&wanted.0)?)
    }

    #[data]
    struct Asked {
        #[serde(default)]
        words: String,
    }

    #[get("/people", read_only)]
    fn people(asked: Query<Asked>) -> Result<Answer> {
        data(&rules::find_people(&asked.words)?)
    }

    #[data]
    struct Told {
        name: Option<String>,
    }

    #[get("/told/{file}", read_only)]
    fn told(file: String, told: Query<Told>) -> Result<Answer> {
        shelf::pointed(file, told.0.name.unwrap_or_default())
    }

    #[delete("/rules/{id}")]
    fn drop_rule(id: Id) -> Result<Answer> {
        rules::drop_rule(&me()?.id, id.get()).map(|_| done())
    }

    #[post("/tags")]
    fn tag(tagging: Json<shelf::Tagging>) -> Result<Answer> {
        let past = shelf::keep_past(&tagging.ids, false)?;
        shelf::tag(&tagging.ids, &tagging.tag, tagging.on)?;
        shelf::changed(past)
    }

    #[post("/labels")]
    fn make_tag(shape: Json<Shape>) -> Result<Answer> {
        shelf::make_tag(&shape).map(|()| done())
    }

    #[put("/tags/{id}")]
    fn shape_tag(id: Id, shape: Json<Shape>) -> Result<Answer> {
        shelf::change_label(id.get(), &shape.name)?;
        shelf::shape_tag(id.get(), &shape).map(|()| done())
    }

    #[post("/own")]
    fn add_field(field: Json<NewField>) -> Result<Answer> {
        own::keep_field(None, &field).map(|()| done())
    }

    #[put("/own/{id}")]
    fn change_field(id: Id, field: Json<NewField>) -> Result<Answer> {
        own::keep_field(Some(id.get()), &field).map(|()| done())
    }

    #[delete("/own/{id}")]
    fn drop_field(id: Id) -> Result<Answer> {
        own::drop_field(id.get()).map(|()| done())
    }

    #[post("/values")]
    fn fill(filled: Json<own::Filled>) -> Result<Answer> {
        let past = shelf::keep_past(&filled.ids, filled.text.trim().is_empty())?;
        own::set(&filled.ids, filled.field, &filled.text)?;
        shelf::changed(past)
    }

    #[post("/links")]
    fn link(linking: Json<own::Linking>) -> Result<Answer> {
        own::link(linking.id, linking.field, linking.other, linking.on).map(|()| done())
    }

    #[get("/documents/{id}/links", read_only)]
    fn links(id: Id) -> Result<Answer> {
        data(&own::links(id.get())?)
    }

    #[get("/documents/{id}/linkable", read_only)]
    fn linkable(id: Id, asked: Query<Asked>) -> Result<Answer> {
        data(&own::linkable(id.get(), &asked.words)?)
    }

    #[put("/labels/{id}")]
    fn change_label(id: Id, name: Json<Name>) -> Result<Answer> {
        shelf::change_label(id.get(), &name.name).map(|()| done())
    }

    #[delete("/labels/{id}")]
    fn drop_label(id: Id) -> Result<Answer> {
        shelf::drop_label(id.get()).map(|()| done())
    }

    #[post("/views")]
    fn keep_view(view: Json<NewView>) -> Result<Answer> {
        let NewView { name, wanted } = view.0;
        shelf::keep_view(&name, wanted).map(|()| done())
    }

    #[delete("/views/{id}")]
    fn drop_view(id: Id) -> Result<Answer> {
        shelf::drop_view(id.get()).map(|()| done())
    }
}

#[acloud::serve]
fn programs_ask(request: acloud::serve::Served) -> acloud::Result<acloud::http::Response> {
    programs::served(&request)
}
