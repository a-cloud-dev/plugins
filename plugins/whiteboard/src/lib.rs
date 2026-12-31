mod ballots;
mod clocks;
mod gone;
mod model;
mod names;
mod remarks;
mod said;
mod start;
mod talk;
mod work;

pub use ballots::{Asked, Ballot, Counted, Vote, Voting};
pub use clocks::{Clock, Left};
pub use gone::Gone;
pub use model::{Opened, Picture, Place};
pub use remarks::{Given, Reaction, Remark, Shown, Spot};
pub use start::{Recent, Start};
pub use talk::{Hit, Made, New};
pub use work::{Added, Editor, Outcome, Saved};

#[acloud::pages]
mod screens {
    use acloud::pages::{Answer, data, done, redirect};
    use acloud::prelude::*;

    use acloud::serde_json::Value;

    use crate::work::Outcome;
    use crate::{ballots, clocks, model, start, talk, work};

    #[data]
    struct Wanted {
        words: Option<String>,
    }

    #[data]
    struct Chosen {
        file: String,
    }

    #[data]
    struct Named {
        name: String,
        folder: Option<String>,
    }

    #[data]
    struct Version {
        version: String,
        kept: Option<u64>,
        pictures: Vec<String>,
        missing: Vec<String>,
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

    #[data]
    struct Body {
        body: Value,
    }

    #[data]
    struct Export {
        name: String,
        ending: String,
        folder: String,
    }

    #[data]
    struct Done {
        done: bool,
    }

    #[data]
    struct Votes {
        thing: String,
        count: i64,
    }

    #[data]
    struct Time {
        left: i64,
        runs: bool,
    }

    #[data]
    struct Sign {
        sign: String,
        given: bool,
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
    fn new(new: Json<Named>) -> Result<Answer> {
        let Named { name, folder } = new.0;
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
        work::screen(&file, work::Look::default())
    }

    #[get("/edit/{file}/with/{other}", read_only)]
    fn edit_with(file: String, other: String) -> Result<Answer> {
        let look = work::Look {
            other: Some(&other),
            ..Default::default()
        };
        work::screen(&file, look)
    }

    #[get("/edit/{file}/talk/{thread}", read_only)]
    fn edit_at(file: String, thread: Id) -> Result<Answer> {
        let look = work::Look {
            thread: Some(thread),
            ..Default::default()
        };
        work::screen(&file, look)
    }

    #[get("/edit/{file}/as/{template}", read_only)]
    fn edit_as(file: String, template: String) -> Result<Answer> {
        let look = work::Look {
            template: Some(&template),
            ..Default::default()
        };
        work::screen(&file, look)
    }

    #[post("/edit/{file}/votings")]
    fn begin_voting(file: String, asked: Json<ballots::Asked>) -> Result<Answer> {
        ballots::begin(&file, asked.0)?;
        Ok(done())
    }

    #[put("/votings/{id}/vote")]
    fn vote(id: Id, given: Json<Votes>) -> Result<Answer> {
        ballots::vote(id, &given.thing, given.count)?;
        Ok(done())
    }

    #[post("/votings/{id}/end")]
    fn end_voting(id: Id) -> Result<Answer> {
        ballots::end(id)?;
        Ok(done())
    }

    #[delete("/votings/{id}")]
    fn delete_voting(id: Id) -> Result<Answer> {
        ballots::delete(id)?;
        Ok(done())
    }

    #[put("/edit/{file}/clock")]
    fn set_clock(file: String, time: Json<Time>) -> Result<Answer> {
        clocks::set(&file, time.left, time.runs)?;
        Ok(done())
    }

    #[delete("/edit/{file}/clock")]
    fn drop_clock(file: String) -> Result<Answer> {
        clocks::drop_from(&file)?;
        Ok(done())
    }

    #[post("/edit/{file}/remarks")]
    fn remark(file: String, new: Json<talk::New>) -> Result<Answer> {
        data(&talk::add(&file, new.0)?)
    }

    #[put("/remarks/{id}")]
    fn change_remark(id: Id, body: Json<Body>) -> Result<Answer> {
        talk::edit(id, body.0.body)?;
        Ok(done())
    }

    #[put("/remarks/{id}/done")]
    fn finish_remark(id: Id, state: Json<Done>) -> Result<Answer> {
        talk::finish(id, state.done)?;
        Ok(done())
    }

    #[put("/remarks/{id}/reaction")]
    fn react(id: Id, sign: Json<Sign>) -> Result<Answer> {
        talk::react(id, &sign.sign, sign.given)?;
        Ok(done())
    }

    #[delete("/remarks/{id}")]
    fn delete_remark(id: Id) -> Result<Answer> {
        talk::delete(id)?;
        Ok(done())
    }

    #[post("/remarks/{id}/back")]
    fn bring_remark_back(id: Id) -> Result<Answer> {
        talk::bring_back(id)?;
        Ok(done())
    }

    #[get("/people", read_only)]
    fn people(wanted: Query<Wanted>) -> Result<Answer> {
        data(&talk::people(wanted.words.as_deref().unwrap_or_default())?)
    }

    #[post("/edit/{file}/seen")]
    fn seen(file: String) -> Result<Answer> {
        model::remember(&work::openable(&file)?)?;
        Ok(done())
    }

    #[post("/edit/{file}/save")]
    fn save(file: String, version: Json<Version>) -> Result<Answer> {
        let saved = work::save(&file, &version.version, version.kept)?;
        if saved.outcome == Outcome::Saved {
            model::spare_pictures(&file, &version.pictures, &version.missing)?;
        }
        data(&saved)
    }

    #[post("/edit/{file}/export")]
    fn export(file: String, wanted: Json<Export>) -> Result<Answer> {
        let Export {
            name,
            ending,
            folder,
        } = wanted.0;
        data(&work::export(&file, &name, &ending, &folder)?)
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

    use crate::{gone, model, remarks};

    #[job(daily = "03:20")]
    fn tidy() -> Result<()> {
        gone::forget_old()?;
        remarks::forget_deleted()?;
        model::drop_spare_pictures()?;
        LOOK_OVER.enqueue(&String::new())
    }

    #[job]
    fn look_over(last: String) -> Result<()> {
        match gone::look_over(&last)? {
            Some(last) => LOOK_OVER.enqueue(&last),
            None => Ok(()),
        }
    }
}

#[acloud::events]
mod heard {
    use acloud::events::platform;
    use acloud::files::Node;
    use acloud::prelude::*;

    use crate::{ballots, gone, model, remarks};

    #[on(platform::FILE_REMOVED)]
    fn removed(node: Node) -> Result<()> {
        gone::mark(node.id())
    }

    #[on(platform::FILE_CHANGED)]
    fn changed(node: Node) -> Result<()> {
        gone::back(node.id())
    }

    #[on(platform::PERSON_REMOVED)]
    fn person_removed(person: String) -> Result<()> {
        remarks::person_gone(&person)?;
        ballots::person_gone(&person)?;
        model::person_gone(&person)
    }
}
