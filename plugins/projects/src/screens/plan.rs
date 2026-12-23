use acloud::pages::{Answer, show};
use acloud::prelude::*;

use super::{Frame, Panel, beside_any, frame, with_files};
use crate::planning::calendar::{self, Calendar};
use crate::planning::plan::{self, Plan};
use crate::planning::program::{self, Program};
use crate::planning::releases::{self, ReleaseView};
use crate::planning::scenarios::ScenarioInput;
use crate::project::config::{self, Looks};

#[acloud::view]
pub struct Plans {
    pub frame: Frame,
    pub plan: Plan,
    pub asked: String,
    pub panel: Option<Panel>,
}

#[acloud::view]
pub struct PlanReleases {
    pub frame: Frame,
    pub projects: Vec<i64>,
    pub asked: String,
    pub releases: Vec<ReleaseView>,
}

#[acloud::view]
pub struct PlanCalendar {
    pub frame: Frame,
    pub projects: Vec<i64>,
    pub asked: String,
    pub config: Looks,
    pub calendar: Calendar,
    pub panel: Option<Panel>,
}

#[acloud::view]
pub struct PlanProgram {
    pub frame: Frame,
    pub projects: Vec<i64>,
    pub asked: String,
    pub config: Looks,
    pub program: Program,
    pub panel: Option<Panel>,
}

#[acloud::data]
pub struct PlanOpen {
    #[serde(default)]
    pub day: String,
    #[serde(default)]
    pub projects: String,
    #[serde(default)]
    pub issue: String,
}

#[acloud::data]
pub struct ScenarioBody {
    pub scenario: ScenarioInput,
    pub back: String,
}

#[acloud::data]
pub struct Leave {
    pub back: String,
}

#[acloud::data]
pub struct Shifts {
    pub shifts: Vec<plan::Shift>,
    pub back: String,
}

fn shown(query: &PlanOpen) -> Result<Answer> {
    let panel = beside_any(&query.issue)?;
    let issue = Panel::issue(panel.as_ref());
    let screen = show(&Plans {
        frame: frame()?,
        plan: plan::of(&query.projects)?,
        asked: query.projects.clone(),
        panel,
    })?;
    with_files(screen, issue)
}

fn show_releases(query: &PlanOpen) -> Result<Answer> {
    let projects = plan::chosen(&query.projects)?;
    show(&PlanReleases {
        frame: frame()?,
        releases: releases::list(&projects)?,
        asked: query.projects.clone(),
        projects,
    })
}

fn show_calendar(query: &PlanOpen) -> Result<Answer> {
    let projects = plan::chosen(&query.projects)?;
    let panel = beside_any(&query.issue)?;
    let issue = Panel::issue(panel.as_ref());
    let screen = show(&PlanCalendar {
        frame: frame()?,
        config: config::looks(&projects)?,
        calendar: calendar::over(&projects, &query.day)?,
        asked: query.projects.clone(),
        projects,
        panel,
    })?;
    with_files(screen, issue)
}

fn show_program(query: &PlanOpen) -> Result<Answer> {
    let projects = plan::chosen(&query.projects)?;
    let panel = beside_any(&query.issue)?;
    let issue = Panel::issue(panel.as_ref());
    let screen = show(&PlanProgram {
        frame: frame()?,
        config: config::looks(&projects)?,
        program: program::of(&projects)?,
        asked: query.projects.clone(),
        projects,
        panel,
    })?;
    with_files(screen, issue)
}

#[acloud::pages(part)]
pub mod pages {
    use acloud::pages::Answer;
    use acloud::prelude::*;

    use super::{Leave, PlanOpen, ScenarioBody, Shifts};
    use crate::once;
    use crate::planning::{plan, scenarios};
    use crate::screens::return_to;

    #[get("/plan")]
    fn show_plan(query: Query<PlanOpen>) -> Result<Answer> {
        once::during(|| super::shown(&query))
    }

    #[get("/plan/releases")]
    fn show_plan_releases(query: Query<PlanOpen>) -> Result<Answer> {
        once::during(|| super::show_releases(&query))
    }

    #[get("/plan/calendar")]
    fn show_plan_calendar(query: Query<PlanOpen>) -> Result<Answer> {
        once::during(|| super::show_calendar(&query))
    }

    #[get("/plan/program")]
    fn show_plan_program(query: Query<PlanOpen>) -> Result<Answer> {
        once::during(|| super::show_program(&query))
    }

    #[post("/plan")]
    fn apply_plan(input: Json<Shifts>) -> Result<Answer> {
        let Shifts { shifts, back } = input.0;
        plan::apply(shifts)?;
        return_to(&back)
    }

    #[post("/plan/scenarios")]
    fn keep_scenario(input: Json<ScenarioBody>) -> Result<Answer> {
        scenarios::keep(input.0.scenario)?;
        return_to(&input.0.back)
    }

    #[put("/plan/scenarios/{id}")]
    fn change_scenario(id: i64, input: Json<ScenarioBody>) -> Result<Answer> {
        scenarios::change(id, input.0.scenario)?;
        return_to(&input.0.back)
    }

    #[delete("/plan/scenarios/{id}")]
    fn remove_scenario(id: i64, input: Json<Leave>) -> Result<Answer> {
        scenarios::remove(id)?;
        return_to(&input.0.back)
    }
}
