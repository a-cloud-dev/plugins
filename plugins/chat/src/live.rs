use acloud::live;
use acloud::pages::Answer;
use acloud::prelude::*;

const INBOX: &str = "inbox";
const ROOM: &str = "room";
const TYPING: &str = "typing";
const DATES: &str = "dates";
const CROWD: &str = "crowd";
const ALL: &str = "all";
const MOST_ALONE: usize = 200;

pub fn inbox_changed(person: &str) -> Result<()> {
    live::changed(Subject::new(INBOX, person))
}

pub fn inboxes_changed(people: &[String]) -> Result<()> {
    if people.is_empty() {
        return Ok(());
    }
    if people.len() > MOST_ALONE {
        return live::changed(Subject::new(CROWD, ALL));
    }
    let inboxes: Vec<Subject> = people
        .iter()
        .map(|person| Subject::new(INBOX, person))
        .collect();
    live::changed_all(&inboxes)
}

pub fn room_changed(room: &str) -> Result<()> {
    live::changed(Subject::new(ROOM, room))
}

pub fn typing_changed(room: &str) -> Result<()> {
    live::changed(Subject::new(TYPING, room))
}

pub fn dates_changed(calendar: &str) -> Result<()> {
    live::changed(Subject::new(DATES, calendar))
}

pub fn with_dates(answer: Answer, calendars: &[String]) -> Answer {
    calendars.iter().fold(answer, |answer, calendar| {
        answer.watch(Subject::new(DATES, calendar), &[])
    })
}

pub fn with_inbox(answer: Answer, person: &str) -> Answer {
    answer
        .watch(Subject::new(INBOX, person), &[])
        .watch(Subject::new(CROWD, ALL), &[])
}

pub fn with_room(answer: Answer, person: &str, room: &str) -> Answer {
    with_inbox(answer, person)
        .watch(Subject::new(ROOM, room), &[])
        .watch(Subject::new(TYPING, room), &["typing"])
}
