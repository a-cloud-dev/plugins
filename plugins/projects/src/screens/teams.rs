use acloud::pages::{Answer, show};
use acloud::prelude::*;

use super::plan::PlanOpen;
use super::{Frame, Panel, beside_any, followed, frame, with_files};
use crate::planning::plan::{self, Plan};
use crate::planning::saved::{self, SavedPlanView};
use crate::project::members::{self, Person};
use crate::teams::TeamInput;

#[acloud::view]
pub struct PlanTeams {
    pub frame: Frame,
    pub plan: Plan,
    pub asked: String,
    pub plans: Vec<SavedPlanView>,
    pub people: Vec<Person>,
    pub panel: Option<Panel>,
}

#[acloud::data]
pub struct TeamBody {
    pub team: TeamInput,
    pub back: String,
}

fn shown(query: &PlanOpen) -> Result<Answer> {
    let watched = plan::chosen(query.asked())?;
    let panel = beside_any(&query.issue)?;
    let issue = Panel::issue(panel.as_ref());
    let screen = show(&PlanTeams {
        frame: frame()?,
        plan: plan::of(query.asked())?,
        asked: query.asked().to_owned(),
        plans: saved::list()?,
        people: members::everyone("")?.people,
        panel,
    })?;
    with_files(followed(screen, &watched), issue)
}

#[acloud::pages(part)]
pub mod pages {
    use acloud::pages::{Answer, data};
    use acloud::prelude::*;

    use super::TeamBody;
    use crate::screens::bodies::Back;
    use crate::screens::plan::PlanOpen;
    use crate::screens::return_to;
    use crate::{once, teams};

    #[get("/plan/teams")]
    fn show_plan_teams(query: Query<PlanOpen>) -> Result<Answer> {
        once::during(|| super::shown(&query))
    }

    #[get("/teams", read_only)]
    fn name_teams() -> Result<Answer> {
        data(&teams::names()?)
    }

    #[post("/teams")]
    fn create_team(input: Json<TeamBody>) -> Result<Answer> {
        teams::create(&input.team)?;
        return_to(&input.back)
    }

    #[put("/teams/{id}")]
    fn change_team(id: i64, input: Json<TeamBody>) -> Result<Answer> {
        teams::change(id, &input.team)?;
        return_to(&input.back)
    }

    #[delete("/teams/{id}")]
    fn remove_team(id: i64, input: Json<Back>) -> Result<Answer> {
        teams::remove(id)?;
        return_to(&input.back)
    }
}
