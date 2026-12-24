use acloud::prelude::*;

use crate::calls::{CallLine, CallView};
use crate::channels::ListedChannel;
use crate::frame::{Frame, RoomLine, Status};
use crate::meetings::MeetingLine;
use crate::notices::NoticeLine;
use crate::teams::TeammateView;

#[acloud::view]
struct Activity {
    frame: Frame,
    notices: Vec<NoticeLine>,
}

#[acloud::view]
struct Teams {
    frame: Frame,
    team: Option<Id>,
    mates: Vec<TeammateView>,
    listed: Vec<ListedChannel>,
}

#[acloud::view]
struct Meetings {
    frame: Frame,
    from: Timestamp,
    meetings: Option<Vec<MeetingLine>>,
    live: Vec<String>,
}

#[acloud::view]
struct Calls {
    frame: Frame,
    calls: Vec<CallLine>,
}

#[acloud::view]
struct InCall {
    frame: Frame,
    room: RoomLine,
    video: bool,
    code: Option<String>,
    call: Option<CallView>,
    status: Status,
}

#[data]
struct Staying {
    here: bool,
}

#[acloud::view]
struct Join {
    frame: Frame,
    title: String,
    problem: Option<String>,
}

#[acloud::pages(part)]
pub mod shown {
    use acloud::ErrorKind;
    use acloud::pages::{Answer, data, done, redirect, show};
    use acloud::prelude::*;

    use super::{Activity, Calls, InCall, Join, Meetings, Staying, Teams};
    use crate::context::caller;
    use crate::datebook;
    use crate::frame::frame;
    use crate::live::{with_dates, with_inbox, with_room};
    use crate::meetings::{Entrance, WantedMeeting};
    use crate::messenger as chat;
    use crate::replan::{self, WantedChange};
    use crate::room::Place;
    use crate::screens::{newest, opened};
    use crate::teams::{TeamPerson, WantedTeam};
    use crate::writing::Outcome;
    use crate::{calls, channels, meetings, notices, teams};

    #[data]
    struct Added {
        people: Vec<TeamPerson>,
    }

    #[data]
    struct Mate {
        person: String,
        #[serde(default)]
        owner: bool,
    }

    #[data]
    struct Renamed {
        name: String,
        about: String,
    }

    #[data]
    struct Instant {
        title: String,
        key: String,
    }

    #[data]
    struct Typed {
        code: String,
    }

    #[data]
    struct Kind {
        #[serde(default)]
        audio: bool,
    }

    #[data]
    struct From {
        from: Option<Timestamp>,
    }

    fn gone_to(path: String) -> Result<Answer> {
        data(&Outcome {
            go: Some(path),
            ..Outcome::default()
        })
    }

    fn noted(note: Option<String>) -> Result<Answer> {
        data(&Outcome {
            note,
            ..Outcome::default()
        })
    }

    #[get("/activity", read_only)]
    fn activity() -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let notices = notices::lines(&caller, &frame.rooms)?;
        let answer = show(&Activity { frame, notices })?;
        Ok(with_inbox(answer, &caller.id))
    }

    #[post("/activity")]
    fn seen_all() -> Result<Answer> {
        notices::seen_all(&caller()?)?;
        Ok(done())
    }

    #[get("/teams")]
    fn every_team() -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        if let Some(line) = newest(&frame, true) {
            return opened(&caller, frame, line, Place::default(), true);
        }
        let answer = show(&Teams {
            frame,
            team: None,
            mates: Vec::new(),
            listed: Vec::new(),
        })?;
        Ok(with_inbox(answer, &caller.id))
    }

    #[get("/teams/{id}", read_only)]
    fn one_team(id: Id) -> Result<Answer> {
        let caller = caller()?;
        let mates = teams::mates(&caller, id)?;
        let frame = frame(&caller)?;
        let joined: Vec<String> = frame.rooms.iter().map(|room| room.id.clone()).collect();
        let mut listed = channels::listed(&caller, &joined, "")?;
        listed.retain(|channel| channel.team == Some(id));
        let answer = show(&Teams {
            frame,
            team: Some(id),
            mates,
            listed,
        })?;
        Ok(with_inbox(answer, &caller.id))
    }

    #[post("/teams")]
    fn create_team(wanted: Json<WantedTeam>) -> Result<Answer> {
        gone_to(format!("/c/{}", teams::create(&caller()?, wanted.0)?))
    }

    #[post("/teams/{id}")]
    fn rename_team(id: Id, renamed: Json<Renamed>) -> Result<Answer> {
        teams::rename(&caller()?, id, &renamed.name, &renamed.about)?;
        Ok(done())
    }

    #[delete("/teams/{id}")]
    fn dissolve_team(id: Id) -> Result<Answer> {
        teams::dissolve(&caller()?, id)?;
        Ok(done())
    }

    #[post("/teams/{id}/people")]
    fn add_mates(id: Id, added: Json<Added>) -> Result<Answer> {
        noted(teams::add(&caller()?, id, &added.people)?)
    }

    #[post("/teams/{id}/remove")]
    fn remove_mate(id: Id, mate: Json<Mate>) -> Result<Answer> {
        noted(teams::remove(&caller()?, id, &mate.person)?)
    }

    #[post("/teams/{id}/leave")]
    fn leave_team(id: Id) -> Result<Answer> {
        let caller = caller()?;
        noted(teams::remove(&caller, id, &caller.id)?)
    }

    #[post("/teams/{id}/owner")]
    fn set_owner(id: Id, mate: Json<Mate>) -> Result<Answer> {
        teams::set_owner(&caller()?, id, &mate.person, mate.owner)?;
        Ok(done())
    }

    #[get("/meetings", read_only)]
    fn coming(asked: Query<From>) -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let from = asked.0.from.unwrap_or_else(Timestamp::now);
        let found = meetings::coming(&caller, &frame.rooms, from)?;
        let calendars = datebook::calendars()?;
        let answer = show(&Meetings {
            live: calls::live_rooms(&frame.rooms)?,
            meetings: found,
            from,
            frame,
        })?;
        Ok(with_dates(with_inbox(answer, &caller.id), &calendars))
    }

    #[post("/meetings")]
    fn plan(wanted: Json<WantedMeeting>) -> Result<Answer> {
        gone_to(format!("/c/{}", meetings::plan(&caller()?, wanted.0)?.room))
    }

    #[post("/meetings/now")]
    fn meet_now(wanted: Json<Instant>) -> Result<Answer> {
        let wanted = wanted.0;
        let made = meetings::begin(&caller()?, &wanted.title, wanted.key)?;
        gone_to(format!("/call/{}", made.room))
    }

    #[post("/c/{room}/meeting")]
    fn arranged(room: String) -> Result<Answer> {
        data(&replan::arranged(&caller()?, &room)?)
    }

    #[post("/c/{room}/meeting/change")]
    fn replan(room: String, wanted: Json<WantedChange>) -> Result<Answer> {
        replan::change(&caller()?, &room, wanted.0)?;
        Ok(done())
    }

    #[post("/c/{room}/cancel")]
    fn cancel(room: String) -> Result<Answer> {
        meetings::cancel(&caller()?, &room)?;
        Ok(done())
    }

    #[post("/join")]
    fn join_code(typed: Json<Typed>) -> Result<Answer> {
        let caller = caller()?;
        let rooms = frame(&caller)?.rooms;
        match meetings::enter(&caller, &rooms, &typed.code)? {
            Entrance::Open(room) => gone_to(format!("/call/{room}")),
            Entrance::Asked(_) => noted(Some("note.waiting".to_owned())),
        }
    }

    #[get("/join/{code}")]
    fn join_link(code: String) -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let (title, problem) = match meetings::enter(&caller, &frame.rooms, &code) {
            Ok(Entrance::Open(room)) => return Ok(redirect(format!("/call/{room}"))),
            Ok(Entrance::Asked(title)) => (title, None),
            Err(error) if error.kind() == ErrorKind::Invalid => {
                (String::new(), Some(error.message().to_owned()))
            }
            Err(error) => return Err(error),
        };
        let answer = show(&Join {
            frame,
            title,
            problem,
        })?;
        Ok(with_inbox(answer, &caller.id))
    }

    #[get("/calls", read_only)]
    fn history() -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let calls = calls::history(&caller, &frame.rooms)?;
        Ok(with_inbox(show(&Calls { frame, calls })?, &caller.id))
    }

    #[get("/call/{room}")]
    fn call(room: String, kind: Query<Kind>) -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let line = frame.rooms.iter().find(|line| line.id == room).cloned();
        let line = line.ok_or_else(Error::not_found)?;
        if line.entering || line.invited {
            chat::join(&caller, &room)?;
        }
        let answer = show(&InCall {
            status: frame.status.clone(),
            call: calls::view(&room)?,
            code: meetings::of_room(&room)?.map(|meeting| meeting.code),
            video: !kind.0.audio,
            room: line,
            frame,
        })?;
        Ok(with_room(answer, &caller.id, &room))
    }

    #[post("/call/{room}/enter")]
    fn enter_call(room: String, kind: Json<Kind>) -> Result<Answer> {
        calls::enter(&caller()?, &room, !kind.audio)?;
        Ok(done())
    }

    #[post("/call/{room}/stay")]
    fn stay_in_call(room: String) -> Result<Answer> {
        data(&Staying {
            here: calls::stay(&caller()?, &room)?,
        })
    }

    #[post("/call/{room}/leave")]
    fn leave_call(room: String) -> Result<Answer> {
        calls::leave(&caller()?, &room)?;
        Ok(done())
    }

    #[post("/call/{room}/decline")]
    fn decline_call(room: String) -> Result<Answer> {
        calls::decline(&caller()?, &room)?;
        Ok(done())
    }
}
