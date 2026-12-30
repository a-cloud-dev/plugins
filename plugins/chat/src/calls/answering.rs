use acloud::prelude::*;

use super::{CallLine, CallView, Pass};
use crate::frame::{Frame, RoomLine, Status};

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
    leads: bool,
    sound: bool,
}

#[data]
struct Staying {
    here: bool,
}

#[data]
struct Entry {
    pass: Option<Pass>,
}

#[acloud::pages(part)]
pub mod answered {
    use acloud::pages::{Answer, data, done, show};
    use acloud::prelude::*;

    use super::{Calls, Entry, InCall, Staying};
    use crate::context::caller;
    use crate::frame::{frame, line_of};
    use crate::live::{with_inbox, with_room};
    use crate::messenger as chat;
    use crate::{calls, meetings};

    #[data]
    struct Kind {
        #[serde(default)]
        audio: bool,
    }

    #[data]
    struct Meant {
        person: Option<String>,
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
        let line = line_of(&caller, &frame, &room)?;
        let line = line.ok_or_else(Error::not_found)?;
        if line.entering || line.invited {
            chat::join(&caller, &room)?;
            chat::even_out(&caller)?;
        }
        let answer = show(&InCall {
            status: frame.status.clone(),
            call: calls::view(&room)?,
            code: meetings::of_room(&room)?.map(|meeting| meeting.code),
            video: !kind.0.audio,
            leads: calls::leads(&caller, &room)?,
            sound: calls::has_sound()?,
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

    #[post("/call/{room}/pass")]
    fn pass(room: String) -> Result<Answer> {
        data(&Entry {
            pass: calls::pass(&caller()?, &room)?,
        })
    }

    #[post("/call/{room}/hush")]
    fn hush(room: String, meant: Json<Meant>) -> Result<Answer> {
        calls::hush(&caller()?, &room, meant.person.as_deref())?;
        Ok(done())
    }

    #[post("/call/{room}/dismiss")]
    fn dismiss(room: String, meant: Json<Meant>) -> Result<Answer> {
        let person = meant
            .0
            .person
            .ok_or_else(|| Error::invalid("problem.nobody"))?;
        calls::dismiss(&caller()?, &room, &person)?;
        Ok(done())
    }

    #[post("/call/{room}/end")]
    fn end_call(room: String) -> Result<Answer> {
        calls::end(&caller()?, &room)?;
        Ok(done())
    }
}
