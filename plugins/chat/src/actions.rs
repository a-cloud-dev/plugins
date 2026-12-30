#[acloud::pages(part)]
pub mod said {
    use crate::messenger::{self as chat, Mark};
    use acloud::pages::{Answer, data, done, files};
    use acloud::prelude::*;

    use crate::context::caller;
    use crate::passing::{self, Passed, Spread};
    use crate::polls::WantedPoll;
    use crate::shelf::WantedReminder;
    use crate::writing::{Outcome, Words};
    use crate::{commands, linked, live, polls, shelf, threads, writing};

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

    fn takes_open_text(caller: &crate::context::Caller, room: &str) -> Result<()> {
        let found = chat::summaries(caller, &[room.to_owned()])?;
        if found.first().ok_or_else(Error::not_found)?.encrypted {
            return Err(Error::conflict("problem.state"));
        }
        Ok(())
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
    struct RemindAt {
        event: String,
        at: Timestamp,
    }

    #[post("/c/{room}/say")]
    fn say(room: String, words: Json<Words>) -> Result<Answer> {
        let caller = caller()?;
        takes_open_text(&caller, &room)?;
        let mut files = files();
        files.extend(linked::brought(&words)?);
        if files.is_empty()
            && words.nodes.is_empty()
            && let Some(outcome) = commands::run(&caller, &room, &words.0)?
        {
            chat::even_out(&caller)?;
            return data(&outcome);
        }
        let outcome = writing::say(&caller, &room, &words.0, &files)?;
        chat::even_out(&caller)?;
        data(&outcome)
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

    #[post("/c/{room}/spread")]
    fn spread(room: String, wished: Json<Spread>) -> Result<Answer> {
        let caller = caller()?;
        let outcome = passing::spread(&caller, &room, wished.0)?;
        chat::even_out(&caller)?;
        data(&outcome)
    }

    #[post("/c/{room}/forward")]
    fn forward(room: String, passed: Json<Passed>) -> Result<Answer> {
        let caller = caller()?;
        passing::forward(&caller, &room, &passed.0)?;
        chat::even_out(&caller)?;
        data(&Outcome::default())
    }

    #[post("/c/{room}/draft")]
    fn draft(room: String, written: Json<Written>) -> Result<Answer> {
        let caller = caller()?;
        takes_open_text(&caller, &room)?;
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
        let caller = caller()?;
        shelf::save(&caller, &room, &pointed.event, pointed.on)?;
        chat::even_out(&caller)?;
        Ok(done())
    }

    #[post("/c/{room}/remind")]
    fn remind_message(room: String, later: Json<RemindAt>) -> Result<Answer> {
        let caller = caller()?;
        shelf::remind_message(&caller, &room, &later.event, later.at)?;
        chat::even_out(&caller)?;
        Ok(done())
    }

    #[post("/reminders")]
    fn remind(wanted: Json<WantedReminder>) -> Result<Answer> {
        let caller = caller()?;
        shelf::remind(&caller, &wanted.0)?;
        chat::even_out(&caller)?;
        Ok(done())
    }
}
