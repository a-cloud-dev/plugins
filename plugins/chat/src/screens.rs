use acloud::pages::{Answer, show};
use acloud::prelude::*;

use crate::answers::{self, AnswersView};
use crate::calls::{self, CallView};
use crate::channels::ListedChannel;
use crate::context::Caller;
use crate::folders::{self, FilesView};
use crate::frame::{Frame, RoomLine};
use crate::linked;
use crate::live::with_room;
use crate::media::{self, Carried};
use crate::meetings;
use crate::messages::MessageView;
use crate::messenger as chat;
use crate::notices::{self, NoticeLine};
use crate::people::PersonLine;
use crate::room::{self, Opened, Place, RoomHead, Seen, ThreadView};
use crate::search::Hit;
use crate::shelf::SavedLine;

#[acloud::view]
struct Talk {
    frame: Frame,
    room: RoomLine,
    head: RoomHead,
    messages: Vec<MessageView>,
    older: Option<String>,
    newer: Option<String>,
    at: Option<String>,
    panel: Option<String>,
    find: Option<String>,
    resting: bool,
    list: Option<String>,
    notices: Vec<NoticeLine>,
    thread: Option<ThreadView>,
    pins: Vec<MessageView>,
    seen: Vec<Seen>,
    typing: Vec<String>,
    answers: Vec<AnswersView>,
    files: Option<FilesView>,
    call: Option<CallView>,
    meeting: Option<String>,
    planned_by_me: bool,
}

#[acloud::view]
struct Home {
    frame: Frame,
}

#[acloud::view]
struct Later {
    frame: Frame,
    state: String,
    saved: Vec<SavedLine>,
}

#[acloud::view]
struct Channels {
    frame: Frame,
    query: String,
    listed: Vec<ListedChannel>,
}

#[acloud::view]
struct Search {
    frame: Frame,
    query: String,
    people: Vec<PersonLine>,
    hits: Vec<Hit>,
    next: Option<String>,
    problem: Option<String>,
}

pub fn newest(frame: &Frame, channels: bool) -> Option<RoomLine> {
    let open = frame.rooms.iter().filter(|line| {
        !line.invited && !line.entering && !line.hidden && line.is_channel() == channels
    });
    open.max_by_key(|line| line.at).cloned()
}

fn carried(
    opened: &mut Opened,
    files: Option<&mut FilesView>,
    first: Option<&str>,
) -> Result<Vec<Carried>> {
    let listed = files.map_or_else(Vec::new, |files| files.messages.iter_mut().collect());
    let threaded = opened.thread.iter_mut().flat_map(|one| &mut one.messages);
    let mut newest_first: Vec<&mut MessageView> = listed
        .into_iter()
        .chain(threaded.rev())
        .chain(opened.messages.iter_mut().rev())
        .collect();
    linked::fill(
        newest_first
            .iter_mut()
            .map(|message| &mut **message)
            .chain(&mut opened.pins),
    )?;
    let copies = media::offered(newest_first.iter().map(|message| &**message), first)?;
    media::mark_ready(newest_first.into_iter(), &copies);
    Ok(copies)
}

pub fn opened(
    caller: &Caller,
    frame: Frame,
    line: RoomLine,
    place: Place,
    resting: bool,
) -> Result<Answer> {
    let room = line.id.clone();
    if line.entering {
        chat::join(caller, &room)?;
        chat::even_out(caller)?;
    }
    let mut files = match place.panel.as_deref() {
        Some("files") => Some(folders::view(caller, &room, &place)?),
        _ => None,
    };
    let list = place.list.clone().filter(|list| list == "activity");
    let notices = match list {
        Some(_) => notices::lines(caller, &frame.rooms)?,
        None => Vec::new(),
    };
    let mut opened = room::open(caller, &room, &place)?;
    let answers = if line.posts {
        answers::answers(caller, &room, &opened.messages)?
    } else {
        Vec::new()
    };
    let copies = carried(&mut opened, files.as_mut(), place.file.as_deref())?;
    let meeting = meetings::of_room(&room)?;
    let answer = show(&Talk {
        frame,
        room: line,
        head: opened.head,
        messages: opened.messages,
        older: opened.older,
        newer: opened.newer,
        at: place.at,
        panel: place.panel,
        find: place.find,
        resting,
        list,
        notices,
        thread: opened.thread,
        pins: opened.pins,
        seen: opened.seen,
        typing: opened.typing,
        call: calls::view(&room)?,
        planned_by_me: meeting
            .as_ref()
            .is_some_and(|meeting| meeting.is_dated_by(&caller.id)),
        meeting: meeting.map(|meeting| meeting.code),
        answers,
        files,
    })?;
    let answer = media::with_files(answer, &copies);
    Ok(with_room(answer, &caller.id, &room))
}

#[acloud::pages(with = [crate::actions::said, crate::rooms::kept, crate::folders::sorted, crate::linked::filed, crate::keeping::kept_files, crate::closing::closed, crate::areas::shown, crate::calls::answering::answered])]
mod pages {
    use acloud::ErrorKind;
    use acloud::pages::{Answer, show};
    use acloud::prelude::*;

    use super::{Channels, Home, Later, Search, newest, opened};
    use crate::context::caller;
    use crate::frame::{frame, line_of};
    use crate::live::with_inbox;
    use crate::room::Place;
    use crate::{beginning, channels, search, shelf};

    #[data]
    struct Typed {
        query: Option<String>,
        after: Option<String>,
        offset: Option<i64>,
    }

    #[data]
    struct Wanted {
        with: Option<String>,
    }

    #[data]
    struct Shown {
        state: Option<String>,
    }

    #[get("/")]
    fn home() -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        match newest(&frame, false) {
            Some(line) => opened(&caller, frame, line, Place::default(), true),
            None => Ok(with_inbox(show(&Home { frame })?, &caller.id)),
        }
    }

    #[get("/c/{room}")]
    fn talk(room: String, place: Query<Place>) -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let line = line_of(&caller, &frame, &room)?;
        let line = line.ok_or_else(Error::not_found)?;
        if line.invited {
            let answer = show(&super::invitation(frame, line))?;
            return Ok(with_inbox(answer, &caller.id));
        }
        opened(&caller, frame, line, place.0, false)
    }

    #[get("/later", read_only)]
    fn later(shown: Query<Shown>) -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let state = shown.0.state.unwrap_or_else(|| "open".to_owned());
        let saved = shelf::lines(&caller, &state, &frame.rooms)?;
        let answer = show(&Later {
            frame,
            state,
            saved,
        })?;
        Ok(with_inbox(answer, &caller.id))
    }

    #[get("/channels", read_only)]
    fn browse(typed: Query<Typed>) -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let query = typed.0.query.unwrap_or_default();
        let joined: Vec<String> = frame.rooms.iter().map(|room| room.id.clone()).collect();
        let listed = channels::listed(&caller, &joined, &query)?;
        let answer = show(&Channels {
            frame,
            query,
            listed,
        })?;
        Ok(with_inbox(answer, &caller.id))
    }

    #[get("/people")]
    fn begin(wanted: Query<Wanted>) -> Result<Answer> {
        beginning::view(&caller()?, &wanted.0.with.unwrap_or_default())
    }

    #[get("/search", read_only)]
    fn find(typed: Query<Typed>) -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let typed = typed.0;
        let query = typed.query.unwrap_or_default();
        let wanted = search::parsed(&query, typed.offset.unwrap_or_default());
        let people = if typed.after.is_none() {
            search::people(&caller, &wanted, &query)?
        } else {
            Vec::new()
        };
        let found = if query.trim().is_empty() {
            Ok(search::Found::default())
        } else {
            search::find(&caller, &frame.rooms, &wanted, typed.after)
        };
        let (found, problem) = match found {
            Ok(found) => (found, None),
            Err(error) if error.kind() == ErrorKind::Invalid => {
                (search::Found::default(), Some(error.message().to_owned()))
            }
            Err(error) => return Err(error),
        };
        let answer = show(&Search {
            frame,
            query,
            people,
            hits: found.hits,
            next: found.next,
            problem,
        })?;
        Ok(with_inbox(answer, &caller.id))
    }
}

fn invitation(frame: Frame, room: RoomLine) -> Talk {
    Talk {
        head: RoomHead::closed(&room.id, &room.topic),
        frame,
        room,
        messages: Vec::new(),
        older: None,
        newer: None,
        at: None,
        panel: None,
        find: None,
        resting: false,
        list: None,
        notices: Vec::new(),
        thread: None,
        pins: Vec::new(),
        seen: Vec::new(),
        typing: Vec::new(),
        answers: Vec::new(),
        files: None,
        call: None,
        meeting: None,
        planned_by_me: false,
    }
}
