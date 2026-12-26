use acloud::prelude::*;

use super::{Turn, alone, check, clock, met, owned, reach, run};
use crate::access::{self, Level, Visible};
use crate::search::run as found;
use crate::tables::{Issue, Rule, Status};
use crate::work::jobs;
use crate::{fail, signals};

const DAILY_ISSUES: usize = 200;

#[acloud::data]
pub struct RunNow {
    pub rule: i64,
}

pub fn reached(rule: &Rule, projects: &[i64]) -> Result<Vec<i64>> {
    let visible: Visible = check::inside(projects)?;
    let ids = access::acting_as(&rule.created_by, || found::every(&rule.query, &visible));
    let mut ids = ids?;
    ids.sort_unstable();
    ids.truncate(DAILY_ISSUES);
    Ok(ids)
}

fn through(rule: &Rule) -> Result<()> {
    let projects = reach::of(rule)?;
    if projects.is_empty() {
        return Ok(());
    }
    if projects.contains(&rule.project_id) {
        alone::once(rule, Turn::of(rule, ""), rule.project_id)?;
    }
    match reached(rule, &projects) {
        Err(error) if error.kind().status() < 500 => {
            acloud::log::warn!("rule {} has no valid condition", rule.id);
            Ok(())
        }
        issues => issues?
            .iter()
            .try_for_each(|issue| run::one(rule, Turn::of(rule, ""), *issue, &projects)),
    }
}

fn all_of(event: &str) -> Result<Vec<Rule>> {
    Rule::query()
        .filter(Rule::EVENT.eq(event.to_owned()))
        .filter(Rule::ENABLED.eq(true))
        .order_by("id")
        .all()
}

pub fn daily() -> Result<()> {
    run::forget_old()
}

pub fn hourly() -> Result<()> {
    all_of("hourly")?.iter().try_for_each(through)?;
    for mut rule in all_of("daily")? {
        let before = rule.ran_on.clone();
        let is_due = clock::due(&mut rule)?;
        if rule.ran_on != before {
            rule = rule.update()?;
        }
        if is_due {
            through(&rule)?;
        }
    }
    Ok(())
}

pub fn begin(id: i64) -> Result<()> {
    let rule = owned(id)?;
    if !["daily", "hourly"].contains(&rule.event.as_str()) || !rule.enabled {
        return Err(fail::invalid(
            "Only a rule that is on and runs by the clock can be run now.",
            "Jetzt ausführen lässt sich nur eine eingeschaltete Regel, die nach der Uhr läuft.",
        ));
    }
    let ids = reached(&rule, &reach::of(&rule)?)?;
    let ids: Vec<Id> = ids.into_iter().map(Id::from).collect();
    met(&Issue::query().filter(Issue::ID.is_in(ids)).all()?)?;
    jobs::RUN_NOW.enqueue(&RunNow { rule: id })
}

pub fn finish(wanted: &RunNow) -> Result<()> {
    let Some(rule) = Rule::find(Id::from(wanted.rule))? else {
        return Ok(());
    };
    through(&rule)?;
    signals::members_changed(rule.project_id)
}

#[acloud::data]
pub struct Fitting {
    pub total: i64,
}

pub fn fitting(project: i64, query: &str) -> Result<Fitting> {
    access::require(project, Level::Admin)?;
    let wanted = found::Wanted {
        query,
        offset: 0,
        limit: 1,
    };
    let (_, total) = found::ids(&wanted, &check::inside(&[project])?)?;
    Ok(Fitting { total })
}

pub fn restatus(from: &Status, to: &Status) -> Result<()> {
    let (old, new) = (from.id.get(), to.id.get());
    let (was, is) = (old.to_string(), new.to_string());
    for mut rule in Rule::query()
        .filter(Rule::PROJECT_ID.eq(from.project_id))
        .all()?
    {
        let actions = rule.steps.0.iter_mut().flat_map(|step| &mut step.actions);
        let moving: Vec<_> = actions
            .filter(|one| one.kind == "move" && one.argument == was)
            .collect();
        let hears = rule.to_status_id == Some(old);
        if moving.is_empty() && !hears {
            continue;
        }
        for one in moving {
            one.argument.clone_from(&is);
        }
        if hears {
            rule.to_status_id = Some(new);
        }
        rule.update()?;
    }
    Ok(())
}
