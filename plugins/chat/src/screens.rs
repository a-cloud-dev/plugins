use crate::calls::CallView;
use crate::channels::ListedChannel;
use crate::frame::{Frame, RoomLine};
use crate::messages::MessageView;
use crate::people::PersonLine;
use crate::room::{AnswersView, RoomHead, Seen, ThreadView};
use crate::search::Hit;
use crate::shelf::SavedLine;
use crate::shelves::DraftLine;
use crate::threads::ThreadLine;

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
    thread: Option<ThreadView>,
    pins: Vec<MessageView>,
    seen: Vec<Seen>,
    typing: Vec<String>,
    answers: Vec<AnswersView>,
    files: Option<Vec<MessageView>>,
    call: Option<CallView>,
    meeting: Option<String>,
}

#[acloud::view]
struct Home {
    frame: Frame,
}

#[acloud::view]
struct Unreads {
    frame: Frame,
    unread: Vec<Hit>,
}

#[acloud::view]
struct Threads {
    frame: Frame,
    threads: Vec<ThreadLine>,
}

#[acloud::view]
struct Later {
    frame: Frame,
    state: String,
    saved: Vec<SavedLine>,
}

#[acloud::view]
struct Drafts {
    frame: Frame,
    drafts: Vec<DraftLine>,
}

#[acloud::view]
struct Channels {
    frame: Frame,
    query: String,
    listed: Vec<ListedChannel>,
}

#[acloud::view]
struct People {
    frame: Frame,
    query: String,
    people: Vec<PersonLine>,
}

#[acloud::view]
struct Search {
    frame: Frame,
    query: String,
    hits: Vec<Hit>,
    next: Option<String>,
    problem: Option<String>,
}

#[acloud::pages(with = [crate::actions::said, crate::rooms::kept, crate::areas::shown])]
mod pages {
    use acloud::ErrorKind;
    use acloud::pages::{Answer, show};
    use acloud::prelude::*;

    use super::{Channels, Drafts, Home, Later, People, Search, Talk, Threads, Unreads};
    use crate::context::caller;
    use crate::frame::frame;
    use crate::live::{with_inbox, with_room};
    use crate::messenger as chat;
    use crate::room::Place;
    use crate::{calls, channels, media, meetings, people, room, search, shelf, shelves, threads};

    #[data]
    struct Typed {
        query: Option<String>,
        after: Option<String>,
        offset: Option<i64>,
    }

    #[data]
    struct Shown {
        state: Option<String>,
    }

    #[get("/", read_only)]
    fn home() -> Result<Answer> {
        let caller = caller()?;
        let answer = show(&Home {
            frame: frame(&caller)?,
        })?;
        Ok(with_inbox(answer, &caller.id))
    }

    #[get("/c/{room}")]
    fn talk(room: String, place: Query<Place>) -> Result<Answer> {
        let caller = caller()?;
        let place = place.0;
        let frame = frame(&caller)?;
        let line = frame.rooms.iter().find(|line| line.id == room).cloned();
        let line = line.ok_or_else(Error::not_found)?;
        if line.invited {
            let answer = show(&super::invitation(frame, line))?;
            return Ok(with_inbox(answer, &caller.id));
        }
        if line.entering {
            chat::join(&room)?;
        }
        let files = match place.panel.as_deref() {
            Some("files") => Some(search::files(&caller, &frame.rooms, &room)?),
            _ => None,
        };
        let opened = room::open(&caller, &room, &place)?;
        let answers = if line.posts {
            room::answers(&caller, &room, &opened.messages)?
        } else {
            Vec::new()
        };
        let threaded = opened.thread.iter().flat_map(|thread| &thread.messages);
        let every: Vec<_> = opened
            .messages
            .iter()
            .chain(threaded)
            .chain(files.iter().flatten())
            .collect();
        let copies = media::copies(&every)?;
        let answer = show(&Talk {
            frame,
            room: line,
            head: opened.head,
            messages: opened.messages,
            older: opened.older,
            newer: opened.newer,
            at: place.at,
            panel: place.panel,
            thread: opened.thread,
            pins: opened.pins,
            seen: opened.seen,
            typing: opened.typing,
            call: calls::view(&room)?,
            meeting: meetings::of_room(&room)?.map(|meeting| meeting.code),
            answers,
            files,
        })?;
        let answer = media::with_files(answer, &copies);
        Ok(with_room(answer, &caller.id, &room))
    }

    #[get("/unreads", read_only)]
    fn unreads() -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let unread = shelves::unread(&caller, &frame.rooms)?;
        Ok(with_inbox(show(&Unreads { frame, unread })?, &caller.id))
    }

    #[get("/threads", read_only)]
    fn followed() -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let threads = threads::lines(&caller, &frame.rooms)?;
        Ok(with_inbox(show(&Threads { frame, threads })?, &caller.id))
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

    #[get("/drafts", read_only)]
    fn drafts() -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let drafts = shelves::drafts(&caller, &frame.rooms)?;
        Ok(with_inbox(show(&Drafts { frame, drafts })?, &caller.id))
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

    #[get("/people", read_only)]
    fn everybody(typed: Query<Typed>) -> Result<Answer> {
        let caller = caller()?;
        let query = typed.0.query.unwrap_or_default();
        let answer = show(&People {
            frame: frame(&caller)?,
            people: people::find(&caller, &query)?,
            query,
        })?;
        Ok(with_inbox(answer, &caller.id))
    }

    #[get("/search", read_only)]
    fn find(typed: Query<Typed>) -> Result<Answer> {
        let caller = caller()?;
        let frame = frame(&caller)?;
        let typed = typed.0;
        let query = typed.query.unwrap_or_default();
        let wanted = search::parsed(&query, typed.offset.unwrap_or_default());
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
        thread: None,
        pins: Vec::new(),
        seen: Vec::new(),
        typing: Vec::new(),
        answers: Vec::new(),
        files: None,
        call: None,
        meeting: None,
    }
}
