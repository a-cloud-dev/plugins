use acloud::Timestamp;
use acloud::blobs::Blob;
use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use crate::calendars::{self, CalendarView};
use crate::events::range::{self, Drawn};
use crate::people::{self, Me};
use crate::provider::Loaded;
use crate::settings::{self, Settings};
use crate::tasks::{self, Shown as Task};

#[acloud::view]
pub struct Calendar {
    pub me: Me,
    pub calendars: Vec<CalendarView>,
    pub settings: Settings,
    pub drawn: Drawn,
    pub tasks: Vec<Task>,
    pub lists: Vec<CalendarView>,
    pub asked: Asked,
    pub exported: bool,
    pub seen: i64,
}

#[acloud::data]
#[derive(Clone, Default)]
pub struct Asked {
    pub event: Option<String>,
    #[serde(default, deserialize_with = "crate::reach::nearest")]
    pub at: Option<i64>,
    pub new: Option<String>,
    pub title: Option<String>,
    pub find: Option<String>,
    pub view: Option<String>,
    pub side: Option<String>,
    pub settings: Option<String>,
}

pub fn calendar(asked: &Asked) -> Result<Calendar> {
    let settings = settings::mine()?.settings;
    let now = Timestamp::now().unix_micros();
    let loaded = Loaded::new()?;
    let drawn = range::drawn_first(&settings.default_view, now / 1_000_000, loaded.open())?;
    let tasks = tasks::listed(loaded.all())?;
    let (open, every) = loaded.calendars()?;
    Ok(Calendar {
        me: people::myself()?,
        calendars: calendars::listed(open)?,
        lists: calendars::lists_in(every)?,
        drawn,
        tasks,
        settings,
        asked: asked.clone(),
        exported: false,
        seen: now,
    })
}

#[acloud::view]
pub struct BeginEvent {
    pub me: Me,
    pub calendars: Vec<CalendarView>,
    pub settings: Settings,
}

#[acloud::view]
pub struct BeginTask {
    pub lists: Vec<CalendarView>,
    pub settings: Settings,
}

pub fn ready(file: &Blob) -> Result<Answer> {
    let shown = Calendar {
        exported: true,
        ..calendar(&Asked::default())?
    };
    Ok(show(&shown)?.file("export", file, Presentation::Download))
}
