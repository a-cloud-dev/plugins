use acloud::pages::{Answer, Presentation, show};
use acloud::prelude::*;

use super::{Frame, Panel, beside, beside_any, followed, frame, with_files};
use crate::goals::{self, GoalChange, GoalDetail, GoalView};
use crate::issue::worklogs::WorklogInput;
use crate::planning::calendar::{self, Calendar, CalendarOpen};
use crate::planning::overview::{self, Overview};
use crate::planning::timesheet::{self, Sheet, SheetOpen};
use crate::project::config::{self, ConfigView};
use crate::project::directory::{self, ProjectView};
use crate::project::members::{self, Colleague, Person};
use crate::web_links::{self, Place, WebLinkInput, WebLinkView};

#[acloud::view]
pub struct Timesheet {
    pub frame: Frame,
    pub sheet: Sheet,
    pub exported: bool,
    pub panel: Option<Panel>,
}

#[acloud::view]
pub struct Goals {
    pub frame: Frame,
    pub goals: Vec<GoalView>,
    pub closed: bool,
    pub detail: Option<GoalDetail>,
    pub people: Vec<Person>,
}

#[acloud::view]
pub struct ProjectCalendar {
    pub frame: Frame,
    pub project: ProjectView,
    pub config: ConfigView,
    pub calendar: Calendar,
    pub panel: Option<Panel>,
}

#[acloud::view]
pub struct ProjectSummary {
    pub frame: Frame,
    pub project: ProjectView,
    pub config: ConfigView,
    pub overview: Overview,
    pub shortcuts: Vec<WebLinkView>,
    pub crew: Vec<Colleague>,
    pub labels: Vec<String>,
}

#[acloud::data]
pub struct SummaryOpen {
    #[serde(default)]
    pub labels: String,
}

impl SummaryOpen {
    fn labels(&self) -> Vec<String> {
        self.labels.split_whitespace().map(str::to_owned).collect()
    }
}

#[acloud::data]
pub struct TimeOpen {
    #[serde(default)]
    pub week: String,
    #[serde(default)]
    pub person: String,
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub issue: String,
    #[serde(default)]
    pub export: String,
}

#[acloud::data]
pub struct TimeBody {
    pub issue: String,
    pub entry: WorklogInput,
    pub back: String,
}

#[acloud::data]
pub struct WebLinkBody {
    pub place: Place,
    pub link: WebLinkInput,
    pub back: String,
}

#[acloud::data]
pub struct WebLinkChange {
    pub link: WebLinkInput,
    pub back: String,
}

#[acloud::data]
pub struct KeysBody {
    pub on: bool,
    pub back: String,
}

#[acloud::data]
pub struct FromDrive {
    pub node: String,
    pub back: String,
}

#[acloud::data]
pub struct Decision {
    pub state: String,
    pub back: String,
}

#[acloud::data]
pub struct GoalsOpen {
    #[serde(default)]
    pub closed: bool,
    #[serde(default)]
    pub goal: i64,
}

#[acloud::data]
pub struct GoalBody {
    pub change: GoalChange,
    pub back: String,
}

fn show_time(query: TimeOpen) -> Result<Answer> {
    let panel = beside_any(&query.issue)?;
    let issue = Panel::issue(panel.as_ref());
    let open = SheetOpen {
        week: query.week,
        person: query.person,
        project: query.project,
    };
    let screen = show(&Timesheet {
        frame: frame()?,
        sheet: timesheet::of(&open)?,
        exported: !query.export.is_empty(),
        panel,
    })?;
    let screen = with_files(screen, issue)?;
    if query.export.is_empty() {
        return Ok(screen);
    }
    let file = timesheet::file(&open)?;
    Ok(screen.file("timesheet.csv", &file, Presentation::Download))
}

fn show_calendar(project: &str, open: &CalendarOpen) -> Result<Answer> {
    let id = directory::resolve(project)?;
    let panel = beside(id, &open.issue)?;
    let issue = Panel::issue(panel.as_ref());
    let screen = show(&ProjectCalendar {
        frame: frame()?,
        project: directory::view(id)?,
        config: config::view(id)?,
        calendar: calendar::of(id, open)?,
        panel,
    })?;
    with_files(followed(screen, &[id]), issue)
}

fn show_summary(project: &str, open: &SummaryOpen) -> Result<Answer> {
    let id = directory::resolve(project)?;
    let labels = open.labels();
    let screen = show(&ProjectSummary {
        frame: frame()?,
        project: directory::view(id)?,
        config: config::view(id)?,
        overview: overview::of(id, &labels)?,
        shortcuts: web_links::list(Place::Project(id))?,
        crew: members::crew(id)?,
        labels,
    })?;
    Ok(followed(screen, &[id]))
}

fn show_all(query: &GoalsOpen) -> Result<Answer> {
    let detail = match query.goal {
        0 => None,
        id => Some(goals::detail(id)?),
    };
    show(&Goals {
        frame: frame()?,
        goals: goals::list(query.closed)?,
        closed: query.closed,
        people: match &detail {
            Some(held) if held.goal.may_edit => members::everyone("")?.people,
            _ => Vec::new(),
        },
        detail,
    })
}

#[acloud::pages(part)]
pub mod pages {
    use acloud::pages::Answer;
    use acloud::prelude::*;

    use super::{
        Decision, FromDrive, GoalBody, GoalsOpen, KeysBody, SummaryOpen, TimeBody, TimeOpen,
    };
    use super::{WebLinkBody, WebLinkChange};
    use crate::issue::{self, attach, worklogs};
    use crate::planning::calendar::CalendarOpen;
    use crate::project::change;
    use crate::project::directory::resolve;
    use crate::screens::bodies::{Back, Words};
    use crate::screens::{IssueOpen, return_to, shown};
    use crate::search::subscriptions::{self, Subscribed};
    use crate::search::words::{self, KnownOpen};
    use crate::{goals, once, web_links};
    use acloud::pages::data;

    #[get("/timesheet")]
    fn show_timesheet(query: Query<TimeOpen>) -> Result<Answer> {
        once::during(|| super::show_time(query.0))
    }

    #[post("/timesheet")]
    fn log_time(input: Json<TimeBody>) -> Result<Answer> {
        worklogs::add(issue::by_key(&input.issue)?, &input.entry)?;
        return_to(&input.back)
    }

    #[put("/timesheet")]
    fn set_time(input: Json<TimeBody>) -> Result<Answer> {
        worklogs::set_day(issue::by_key(&input.issue)?, &input.entry)?;
        return_to(&input.back)
    }

    #[get("/{project}/issues/{key}")]
    fn show_issue(project: String, key: String, query: Query<IssueOpen>) -> Result<Answer> {
        once::during(|| shown::show_issue(&project, &key, query.pack))
    }

    #[get("/{project}/calendar")]
    fn show_calendar(project: String, query: Query<CalendarOpen>) -> Result<Answer> {
        once::during(|| super::show_calendar(&project, &query))
    }

    #[get("/{project}/summary")]
    fn show_summary(project: String, query: Query<SummaryOpen>) -> Result<Answer> {
        once::during(|| super::show_summary(&project, &query))
    }

    #[get("/goals")]
    fn show_goals(query: Query<GoalsOpen>) -> Result<Answer> {
        once::during(|| super::show_all(&query))
    }

    #[get("/filters/{id}")]
    fn show_filter(id: i64) -> Result<Answer> {
        once::during(|| crate::screens::shown::search_filter(id))
    }

    #[put("/filters/{id}/subscription")]
    fn subscribe(id: i64, input: Json<Subscribed>) -> Result<Answer> {
        data(&subscriptions::choose(id, &input)?)
    }

    #[put("/{project}/releases/{id}/approval")]
    fn decide_release(project: String, id: i64, input: Json<Decision>) -> Result<Answer> {
        change::decide(resolve(&project)?, id, &input.state)?;
        return_to(&input.back)
    }

    #[post("/issues/{id}/attachments/drive")]
    fn attach_from_drive(id: i64, input: Json<FromDrive>) -> Result<Answer> {
        attach::attach_from_drive(id, &input.node)?;
        return_to(&input.back)
    }

    #[post("/weblinks")]
    fn add_web_link(input: Json<WebLinkBody>) -> Result<Answer> {
        web_links::add(input.place, &input.link)?;
        return_to(&input.back)
    }

    #[put("/weblinks/{id}")]
    fn change_web_link(id: i64, input: Json<WebLinkChange>) -> Result<Answer> {
        web_links::change(id, &input.link)?;
        return_to(&input.back)
    }

    #[delete("/weblinks/{id}")]
    fn remove_web_link(id: i64, input: Json<Back>) -> Result<Answer> {
        web_links::remove(id)?;
        return_to(&input.back)
    }

    #[put("/keys")]
    fn turn_keys(input: Json<KeysBody>) -> Result<Answer> {
        crate::keys::turn(input.on)?;
        return_to(&input.back)
    }

    #[delete("/rules/{id}/projects/{project}")]
    fn leave_rule(id: i64, project: String, input: Json<Back>) -> Result<Answer> {
        crate::rules::leave(id, resolve(&project)?)?;
        return_to(&input.back)
    }

    #[post("/rules/{id}/run")]
    fn run_rule(id: i64, input: Json<Back>) -> Result<Answer> {
        crate::rules::begin(id)?;
        return_to(&input.back)
    }

    #[post("/issues/{id}/rules/{rule}")]
    fn pick_rule(id: i64, rule: i64, input: Json<Back>) -> Result<Answer> {
        crate::rules::pick(id, rule)?;
        return_to(&input.back)
    }

    #[get("/{project}/fitting", read_only)]
    fn count_fitting(project: String, query: Query<Words>) -> Result<Answer> {
        acloud::pages::data(&crate::rules::fitting(resolve(&project)?, &query.q)?)
    }

    #[get("/words", read_only)]
    fn show_words(query: Query<KnownOpen>) -> Result<Answer> {
        acloud::pages::data(&words::known(&query)?)
    }

    #[get("/epics", read_only)]
    fn show_epics() -> Result<Answer> {
        acloud::pages::data(&crate::issue::picks::epics(None)?)
    }

    #[post("/goals")]
    fn change_goal(input: Json<GoalBody>) -> Result<Answer> {
        let GoalBody { change, back } = input.0;
        match goals::change(change)? {
            Some(made) => return_to(&format!("/goals?goal={made}")),
            None => return_to(&back),
        }
    }
}
