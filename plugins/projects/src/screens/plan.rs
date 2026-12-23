use acloud::pages::{Answer, show};
use acloud::prelude::*;

use super::{Frame, Panel, beside_any, frame, with_files};
use crate::planning::plan::{self, Plan};

#[acloud::view]
pub struct Plans {
    pub frame: Frame,
    pub plan: Plan,
    pub asked: String,
    pub panel: Option<Panel>,
}

#[acloud::data]
pub struct PlanOpen {
    #[serde(default)]
    pub projects: String,
    #[serde(default)]
    pub issue: String,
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

#[acloud::pages(part)]
pub mod pages {
    use acloud::pages::Answer;
    use acloud::prelude::*;

    use super::{PlanOpen, Shifts};
    use crate::once;
    use crate::planning::plan;
    use crate::screens::return_to;

    #[get("/plan")]
    fn show_plan(query: Query<PlanOpen>) -> Result<Answer> {
        once::during(|| super::shown(&query))
    }

    #[post("/plan")]
    fn apply_plan(input: Json<Shifts>) -> Result<Answer> {
        let Shifts { shifts, back } = input.0;
        plan::apply(shifts)?;
        return_to(&back)
    }
}
