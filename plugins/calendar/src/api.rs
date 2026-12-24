#[acloud::export(version = "1.0.0")]
pub mod dates {
    use acloud::prelude::*;

    use crate::dates;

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

    pub fn calendars() -> Result<Vec<String>> {
        dates::read::calendars()
    }

    pub fn between(app: String, from: i64, to: i64) -> Result<Vec<Dated>> {
        dates::read::between(&app, from, to)
    }

    pub fn plan(app: String, wanted: Planned) -> Result<()> {
        dates::plan::plan(&app, &wanted)
    }

    pub fn cancel(app: String, key: String) -> Result<bool> {
        dates::plan::cancel(&app, &key)
    }
}
