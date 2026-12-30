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
    pub at: Option<i64>,
    pub new: Option<String>,
    pub title: Option<String>,
    pub find: Option<String>,
    pub view: Option<String>,
    pub side: Option<String>,
    pub settings: Option<String>,
}

fn calendar(asked: &Asked) -> Result<Calendar> {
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

fn ready(file: &Blob) -> Result<Answer> {
    let shown = Calendar {
        exported: true,
        ..calendar(&Asked::default())?
    };
    Ok(show(&shown)?.file("export", file, Presentation::Download))
}

#[acloud::pages]
mod pages {
    use acloud::pages::{Answer, data, done, show};
    use acloud::prelude::*;

    use super::Asked;
    use crate::around;
    use crate::calendars::{self, Wanted};
    use crate::clearing::{self, Back, List};
    use crate::events::days::{self, Asked as DaysAsked};
    use crate::events::edit::{self, Create, Delete, Forward, Reply, Update};
    use crate::events::range::{self, Asked as Span};
    use crate::events::trash::{self, Asked as TrashAsked};
    use crate::events::{search, undo};
    use crate::feeds::{self, Country, Wanted as Subscribe};
    use crate::files::{self, Chosen, Ids, Place, Saved};
    use crate::groups;
    use crate::importing::{self, From, Part, Text};
    use crate::people;
    use crate::provider::{self, Watched};
    use crate::queries::{BusyAsked, OfGroup, Shown, UndoAsked, Words};
    use crate::settings::{self, Settings};
    use crate::sharing::{self, Wanted as Share};
    use crate::tasks::{self, Asked as Task, Spot};
    use crate::transfer::{self, Asked as Exported};
    use crate::writing::{self, Written};

    #[get("/")]
    fn home(asked: Query<Asked>) -> Result<Answer> {
        provider::begin()?;
        crate::store::open_all_for_search()
            .unwrap_or_else(|why| acloud::log::warn!("not in the search: {}", why.message()));
        let shown = super::calendar(&asked)?;
        let start = show(&shown)?;
        let stored = shown
            .calendars
            .iter()
            .filter(|one| one.id != crate::birthdays::ID);
        let held: Vec<&str> = stored.map(|one| one.id.as_str()).collect();
        let lists = sharing::lists_of(&acloud::me()?.id);
        Ok(lists
            .into_iter()
            .chain(around::watched(&held))
            .fold(start, |answer, about| answer.watch(about, &["seen"])))
    }

    #[get("/calendars")]
    fn list_calendars() -> Result<Answer> {
        provider::begin()?;
        data(&calendars::list()?)
    }

    #[get("/offers", read_only)]
    fn list_offers() -> Result<Answer> {
        data(&calendars::offers()?)
    }

    #[put("/calendars/{id}/listed")]
    fn list_calendar(id: String, wanted: Json<Shown>) -> Result<Answer> {
        provider::list(&id, wanted.shown)?;
        Ok(done())
    }

    #[post("/calendars")]
    fn create_calendar(wanted: Json<Wanted>) -> Result<Answer> {
        data(&calendars::create(&wanted)?)
    }

    #[put("/calendars/{id}")]
    fn update_calendar(id: String, wanted: Json<Wanted>) -> Result<Answer> {
        data(&calendars::update(&id, &wanted)?)
    }

    #[delete("/calendars/{id}")]
    fn delete_calendar(id: String) -> Result<Answer> {
        calendars::delete(&id)?;
        Ok(done())
    }

    #[post("/calendars/{id}/leave")]
    fn leave_calendar(id: String) -> Result<Answer> {
        provider::leave(&id)?;
        Ok(done())
    }

    #[put("/calendars/{id}/shown")]
    fn show_calendar(id: String, wanted: Json<Shown>) -> Result<Answer> {
        settings::show(&id, wanted.shown)?;
        Ok(done())
    }

    #[get("/calendars/{id}/watched", read_only)]
    fn watched(id: String) -> Result<Answer> {
        data(&provider::watched(&id)?)
    }

    #[put("/calendars/{id}/watched")]
    fn watch(id: String, wanted: Json<Watched>) -> Result<Answer> {
        provider::watch(&id, wanted.0)?;
        Ok(done())
    }

    #[get("/calendars/{id}/shares", read_only)]
    fn list_shares(id: String) -> Result<Answer> {
        data(&sharing::list(&id)?)
    }

    #[put("/calendars/{id}/shares")]
    fn grant_share(id: String, wanted: Json<Share>) -> Result<Answer> {
        data(&sharing::grant(&id, &wanted)?)
    }

    #[delete("/calendars/{id}/shares/{share}")]
    fn revoke_share(id: String, share: String) -> Result<Answer> {
        data(&sharing::revoke(&id, &share)?)
    }

    #[post("/calendars/{id}/import")]
    fn import_events(id: String, input: Json<Text>) -> Result<Answer> {
        data(&importing::import(&id, &input.text)?)
    }

    #[post("/calendars/{id}/import/plan")]
    fn plan_import(id: String) -> Result<Answer> {
        data(&importing::plan(&id)?)
    }

    #[post("/calendars/{id}/import/part")]
    fn import_part(id: String, wanted: Json<Part>) -> Result<Answer> {
        data(&importing::part(&id, &wanted)?)
    }

    #[post("/import/text")]
    fn read_import(place: Json<From>) -> Result<Answer> {
        data(&importing::text(&place)?)
    }

    #[post("/files")]
    fn add_files() -> Result<Answer> {
        data(&files::take()?)
    }

    #[post("/files/chosen")]
    fn add_chosen_file(chosen: Json<Chosen>) -> Result<Answer> {
        data(&files::take_chosen(&chosen)?)
    }

    #[post("/files/rows")]
    fn file_rows(asked: Json<Ids>) -> Result<Answer> {
        data(&files::rows(&asked)?)
    }

    #[post("/files/save")]
    fn save_file(saved: Json<Saved>) -> Result<Answer> {
        data(&files::save(saved.0)?)
    }

    #[get("/files/{key}")]
    fn give_file(key: String, place: Query<Place>) -> Result<Answer> {
        super::ready(&files::give(&key, place.0)?)
    }

    #[post("/exports")]
    fn begin_export(asked: Json<Exported>) -> Result<Answer> {
        data(&transfer::begin(&asked)?)
    }

    #[post("/exports/{id}")]
    fn go_on_with_export(id: Id) -> Result<Answer> {
        data(&transfer::go_on(id)?)
    }

    #[get("/exports/{id}")]
    fn give_export(id: Id) -> Result<Answer> {
        super::ready(&transfer::file(id)?)
    }

    #[put("/settings")]
    fn save_settings(wanted: Json<Settings>) -> Result<Answer> {
        data(&settings::save(wanted.0)?)
    }

    #[get("/events", read_only)]
    fn list_events(span: Query<Span>) -> Result<Answer> {
        data(&range::between(&span)?)
    }

    #[get("/days", read_only)]
    fn count_days(asked: Query<DaysAsked>) -> Result<Answer> {
        data(&days::count(&asked)?)
    }

    #[post("/events")]
    fn create_event(wanted: Json<Create>) -> Result<Answer> {
        data(&edit::create(&wanted)?)
    }

    #[put("/events")]
    fn update_event(wanted: Json<Update>) -> Result<Answer> {
        data(&edit::update(&wanted)?)
    }

    #[post("/events/delete")]
    fn delete_event(wanted: Json<Delete>) -> Result<Answer> {
        data(&edit::delete(&wanted)?)
    }

    #[post("/events/answer")]
    fn answer_event(wanted: Json<Reply>) -> Result<Answer> {
        data(&edit::answer(&wanted)?)
    }

    #[post("/events/forward")]
    fn forward_event(wanted: Json<Forward>) -> Result<Answer> {
        edit::forward(&wanted)?;
        Ok(done())
    }

    #[post("/events/message")]
    fn write_to_guests(wanted: Json<Written>) -> Result<Answer> {
        data(&writing::write(&wanted)?)
    }

    #[post("/events/undo")]
    fn undo_change(wanted: Json<UndoAsked>) -> Result<Answer> {
        let id = wanted.change_id.parse().map_err(|_| Error::not_found())?;
        data(&undo::undo(id)?)
    }

    #[post("/feeds")]
    fn subscribe(wanted: Json<Subscribe>) -> Result<Answer> {
        data(&feeds::create(&wanted)?)
    }

    #[get("/feeds/regions")]
    fn list_regions(asked: Query<Country>) -> Result<Answer> {
        data(&feeds::regions(&asked)?)
    }

    #[post("/feeds/{id}/read")]
    fn read_feed(id: String) -> Result<Answer> {
        feeds::read_now(&id)?;
        data(&calendars::list()?)
    }

    #[get("/tasks", read_only)]
    fn list_tasks() -> Result<Answer> {
        data(&tasks::list()?)
    }

    #[post("/tasks")]
    fn create_task(wanted: Json<Task>) -> Result<Answer> {
        data(&tasks::create(&wanted)?)
    }

    #[get("/tasks/lists", read_only)]
    fn list_task_lists() -> Result<Answer> {
        data(&calendars::lists()?)
    }

    #[put("/tasks/place")]
    fn place_task(wanted: Json<Spot>) -> Result<Answer> {
        data(&tasks::place(&wanted)?)
    }

    #[post("/tasks/lists")]
    fn create_task_list(wanted: Json<Wanted>) -> Result<Answer> {
        data(&calendars::create_list(&wanted)?)
    }

    #[put("/tasks")]
    fn change_task(wanted: Json<Task>) -> Result<Answer> {
        data(&tasks::change(&wanted)?)
    }

    #[post("/tasks/clear")]
    fn clear_tasks(wanted: Json<List>) -> Result<Answer> {
        data(&clearing::clear(&wanted)?)
    }

    #[post("/tasks/unclear")]
    fn unclear_tasks(wanted: Json<Back>) -> Result<Answer> {
        data(&clearing::unclear(&wanted)?)
    }

    #[post("/tasks/delete")]
    fn delete_task(wanted: Json<Task>) -> Result<Answer> {
        data(&clearing::remove(&wanted)?)
    }

    #[get("/trash", read_only)]
    fn list_trash(asked: Query<TrashAsked>) -> Result<Answer> {
        data(&trash::list(&asked)?)
    }

    #[post("/trash/{id}/restore")]
    fn restore_event(id: Id) -> Result<Answer> {
        data(&trash::restore(id)?)
    }

    #[delete("/trash/{id}")]
    fn drop_thrown(id: Id) -> Result<Answer> {
        trash::drop_for_good(Some(id))?;
        Ok(done())
    }

    #[delete("/trash")]
    fn empty_trash() -> Result<Answer> {
        trash::drop_for_good(None)?;
        Ok(done())
    }

    #[get("/search", read_only)]
    fn search_events(words: Query<Words>) -> Result<Answer> {
        data(&search::search(&words.q)?)
    }

    #[get("/people", read_only)]
    fn find_people(words: Query<Words>) -> Result<Answer> {
        data(&people::find(&words.q)?)
    }

    #[get("/guests", read_only)]
    fn find_guests(words: Query<Words>) -> Result<Answer> {
        data(&people::guests(&words.q)?)
    }

    #[get("/members", read_only)]
    fn group_members(asked: Query<OfGroup>) -> Result<Answer> {
        data(&groups::members(&asked.group)?)
    }

    #[get("/busy", read_only)]
    fn busy_times(asked: Query<BusyAsked>) -> Result<Answer> {
        let meeting = asked.event.as_deref().zip(asked.at);
        data(&people::busy(
            &asked.people,
            (asked.from, asked.to),
            meeting,
        )?)
    }
}
