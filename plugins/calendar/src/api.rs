#[acloud::export(version = "1.6.0")]
pub mod dates {
    use acloud::prelude::*;

    use crate::dates;

    #[derive(Debug, PartialEq, Eq)]
    pub enum Repeat {
        Never,
        Daily,
        Workdays,
        Weekly,
        Monthly,
    }

    pub struct Attendee {
        pub name: String,
        pub address: String,
    }

    pub struct Dated {
        pub uid: String,
        pub key: Option<String>,
        pub calendar: String,
        pub title: String,
        pub place: String,
        pub guests: Vec<Attendee>,
        pub start: i64,
        pub end: i64,
        pub whole_day: bool,
        pub busy_only: bool,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub struct Planned {
        pub key: String,
        pub title: String,
        pub text: String,
        pub place: String,
        pub time_zone: String,
        pub start: String,
        pub end: String,
        pub repeat: Repeat,
        pub guests: Vec<String>,
    }

    pub struct Standing {
        pub now: Planned,
        pub own_rhythm: bool,
        pub whole_day: bool,
        pub others: Vec<Attendee>,
    }

    #[derive(Debug, PartialEq, Eq)]
    pub struct Span {
        pub start: String,
        pub end: String,
        pub time_zone: String,
    }

    pub struct Changes {
        pub title: Option<String>,
        pub text: Option<String>,
        pub place: Option<String>,
        pub when: Option<Span>,
        pub repeat: Option<Repeat>,
        pub guests: Option<Vec<String>>,
    }

    pub enum Reply {
        Yes,
        Maybe,
        No,
    }

    pub struct Invited {
        pub title: String,
        pub start: i64,
        pub end: i64,
        pub whole_day: bool,
        pub repeats: bool,
        pub place: String,
        pub organizer: String,
        pub address: String,
        pub is_guest: bool,
        pub answer: Option<Reply>,
        pub called_off: bool,
        pub outdated: bool,
    }

    pub struct Letter {
        pub from: String,
        pub to: String,
        pub subject: String,
        pub text: String,
        pub calendar: String,
    }

    pub struct Taken {
        pub start: i64,
        pub end: i64,
        pub is_tentative: bool,
    }

    pub struct BusyTimes {
        pub person: String,
        pub is_visible: bool,
        pub taken: Vec<Taken>,
    }

    pub fn busy(people: Vec<String>, from: i64, to: i64) -> Result<Vec<BusyTimes>> {
        dates::read::busy(&people, from, to)
    }

    pub fn reached_at(addresses: Vec<String>) -> Result<()> {
        crate::reached::remember(&addresses)
    }

    pub fn calendars() -> Result<Vec<String>> {
        dates::read::calendars()
    }

    pub fn between(app: String, from: i64, to: i64) -> Result<Vec<Dated>> {
        dates::key::is_said_by(&app)?;
        dates::read::between(&app, from, to)
    }

    pub fn plan(app: String, wanted: Planned) -> Result<()> {
        dates::key::is_said_by(&app)?;
        dates::plan::plan(&app, &wanted)
    }

    pub fn meeting(app: String, key: String) -> Result<Option<Standing>> {
        dates::key::is_said_by(&app)?;
        dates::standing::meeting(&app, &key)
    }

    pub fn change(app: String, key: String, wanted: Changes) -> Result<bool> {
        dates::key::is_said_by(&app)?;
        dates::standing::change(&app, &key, &wanted)
    }

    pub fn cancel(app: String, key: String) -> Result<bool> {
        dates::key::is_said_by(&app)?;
        dates::plan::cancel(&app, &key)
    }

    pub fn invitation(text: String) -> Result<Option<Invited>> {
        dates::invited::invitation(&text)
    }

    pub fn respond(text: String, answer: Reply) -> Result<()> {
        dates::invited::respond(&text, None, &answer)
    }

    pub fn arrived(text: String, sender: String) -> Result<bool> {
        crate::answers::arrived(&text, &sender)
    }

    pub fn respond_to(text: String, sender: String, answer: Reply) -> Result<()> {
        dates::invited::respond(&text, Some(&sender), &answer)
    }

    pub fn answer(text: String, sender: String, answer: Reply) -> Result<Option<Letter>> {
        dates::invited::answer(&text, &sender, &answer)
    }
}
