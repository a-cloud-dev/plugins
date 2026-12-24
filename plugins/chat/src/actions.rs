#[acloud::pages(part)]
pub mod said {
    use crate::messenger::{self as chat, Mark};
    use acloud::pages::{Answer, data, done, files};
    use acloud::prelude::*;

    use crate::context::caller;
    use crate::polls::WantedPoll;
    use crate::shelf::WantedReminder;
    use crate::writing::{Outcome, Words};
    use crate::{commands, live, polls, shelf, threads, writing};

    #[data]
    struct Pointed {
        event: String,
        #[serde(default)]
        on: bool,
        #[serde(default)]
        key: String,
    }

    #[data]
    struct Cast {
        event: String,
        chosen: Vec<usize>,
    }

    #[data]
    struct Changed {
        event: String,
        text: String,
        key: String,
    }

    #[data]
    struct Reaction {
        event: String,
        reaction: String,
        key: String,
    }

    #[data]
    struct Written {
        thread: Option<String>,
        text: String,
    }

    #[data]
    struct Typing {
        on: bool,
    }

    #[data]
    struct Place {
        event: Option<String>,
    }

    fn newest(caller: &crate::context::Caller, room: &str) -> Result<String> {
        let found = chat::summaries(caller, &[room.to_owned()])?;
        let room = found.into_iter().next().ok_or_else(Error::not_found)?;
        Ok(room.latest.ok_or_else(Error::not_found)?.id)
    }

    #[data]
    struct Reached {
        event: Option<String>,
        root: Option<String>,
        replies: Option<i64>,
    }

    #[data]
    struct ReadRooms {
        marks: Vec<ReadRoom>,
    }

    #[data]
    struct ReadRoom {
        room: String,
        event: String,
    }

    #[data]
    struct Passed {
        event: String,
        to: Vec<String>,
        text: String,
        key: String,
    }

    #[data]
    struct RemindAt {
        event: String,
        at: Timestamp,
    }

    #[post("/c/{room}/say")]
    fn say(room: String, words: Json<Words>) -> Result<Answer> {
        let caller = caller()?;
        let files = files();
        if files.is_empty()
            && let Some(outcome) = commands::run(&caller, &room, &words.0)?
        {
            return data(&outcome);
        }
        data(&writing::say(&caller, &room, &words.0, &files)?)
    }

    #[post("/c/{room}/poll")]
    fn ask(room: String, wanted: Json<WantedPoll>) -> Result<Answer> {
        data(&polls::ask(&caller()?, &room, wanted.0)?)
    }

    #[post("/c/{room}/vote")]
    fn vote(room: String, cast: Json<Cast>) -> Result<Answer> {
        polls::vote(&caller()?, &room, &cast.event, &cast.chosen)?;
        Ok(done())
    }

    #[post("/c/{room}/poll/close")]
    fn close_poll(room: String, pointed: Json<Pointed>) -> Result<Answer> {
        polls::close(&caller()?, &room, &pointed.event)?;
        Ok(done())
    }

    #[post("/c/{room}/edit")]
    fn edit(room: String, changed: Json<Changed>) -> Result<Answer> {
        let caller = caller()?;
        writing::edit(&caller, &room, &changed.event, &changed.text, &changed.key)?;
        Ok(done())
    }

    #[post("/c/{room}/remove")]
    fn remove(room: String, pointed: Json<Pointed>) -> Result<Answer> {
        let caller = caller()?;
        writing::hide(&caller, &room, &pointed.event, &pointed.key)?;
        Ok(done())
    }

    #[post("/c/{room}/restore")]
    fn restore(room: String, pointed: Json<Pointed>) -> Result<Answer> {
        writing::restore(&caller()?, &room, &pointed.event)?;
        Ok(done())
    }

    #[post("/c/{room}/react")]
    fn react(room: String, given: Json<Reaction>) -> Result<Answer> {
        writing::react(&caller()?, &room, &given.event, &given.reaction, &given.key)?;
        Ok(done())
    }

    #[post("/c/{room}/forward")]
    fn forward(room: String, passed: Json<Passed>) -> Result<Answer> {
        let caller = caller()?;
        writing::forward(
            &caller,
            &room,
            passed.0.event,
            &passed.0.to,
            &passed.0.text,
            &passed.0.key,
        )?;
        data(&Outcome::default())
    }

    #[post("/c/{room}/draft")]
    fn draft(room: String, written: Json<Written>) -> Result<Answer> {
        let caller = caller()?;
        chat::summaries(&caller, std::slice::from_ref(&room))?
            .first()
            .ok_or_else(Error::not_found)?;
        writing::keep_draft(&caller.id, &room, written.thread.as_deref(), &written.text)?;
        Ok(done())
    }

    #[post("/c/{room}/typing")]
    fn typing(room: String, typing: Json<Typing>) -> Result<Answer> {
        let caller = caller()?;
        chat::set_typing(&caller, &room, typing.on)?;
        live::typing_changed(&room)?;
        Ok(done())
    }

    #[post("/c/{room}/seen")]
    fn seen(room: String, reached: Json<Reached>) -> Result<Answer> {
        let caller = caller()?;
        let reached = reached.0;
        let event = match reached.event {
            Some(event) => event,
            None => newest(&caller, &room)?,
        };
        let mark = Mark { room, event };
        writing::read_up_to(&caller, vec![mark])?;
        if let Some(root) = &reached.root {
            threads::seen(&caller.id, root, reached.replies.unwrap_or_default())?;
        }
        Ok(done())
    }

    #[post("/seen")]
    fn seen_all(read: Json<ReadRooms>) -> Result<Answer> {
        let marks = read.0.marks.into_iter().map(|mark| Mark {
            room: mark.room,
            event: mark.event,
        });
        writing::read_up_to(&caller()?, marks.take(100).collect())?;
        Ok(done())
    }

    #[post("/seen/all")]
    fn seen_everything() -> Result<Answer> {
        let caller = caller()?;
        writing::read_up_to(&caller, crate::frame::unread_marks(&caller)?)?;
        Ok(done())
    }

    #[post("/c/{room}/unread")]
    fn unread(room: String, place: Json<Place>) -> Result<Answer> {
        let caller = caller()?;
        let event = match place.0.event {
            Some(event) => event,
            None => newest(&caller, &room)?,
        };
        shelf::unread_from(&caller, &room, &event)?;
        Ok(done())
    }

    #[post("/c/{room}/follow")]
    fn follow(room: String, pointed: Json<Pointed>) -> Result<Answer> {
        threads::set_following(&caller()?, &room, &pointed.event, pointed.on)?;
        live::room_changed(&room)?;
        Ok(done())
    }

    #[post("/c/{room}/save")]
    fn save(room: String, pointed: Json<Pointed>) -> Result<Answer> {
        shelf::save(&caller()?, &room, &pointed.event, pointed.on)?;
        Ok(done())
    }

    #[post("/c/{room}/remind")]
    fn remind_message(room: String, later: Json<RemindAt>) -> Result<Answer> {
        shelf::remind_message(&caller()?, &room, &later.event, later.at)?;
        Ok(done())
    }

    #[post("/reminders")]
    fn remind(wanted: Json<WantedReminder>) -> Result<Answer> {
        shelf::remind(&caller()?, &wanted.0)?;
        Ok(done())
    }
}
