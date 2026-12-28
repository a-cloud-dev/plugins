use acloud::Error;
use acloud::http::Json;
use acloud::prelude::*;

use super::gate::{Gate, demand, is_known, own_names};
use super::offers::Facts;
use super::shape;
use crate::access::{self, Level};
use crate::issue::history::Changes;
use crate::issue::{fields, watch};
use crate::names::Names;
use crate::rules;
use crate::tables::{Activity, Issue, Project, Transition};
use crate::{fail, input, once};

const WHO: [&str; 5] = ["member", "assignee", "reporter", "admin", "people"];
const EXCEPT: [&str; 4] = ["", "assignee", "reporter", "mover"];
const ASSIGN: [&str; 4] = ["", "me", "reporter", "nobody"];
const MOST_PEOPLE: usize = 50;
const TOLD_LETTERS: usize = 200;

fn refusal(who: &str) -> Error {
    match who {
        "assignee" => fail::invalid(
            "Only the assignee may take this step.",
            "Diesen Schritt darf nur die zugewiesene Person gehen.",
        ),
        "reporter" => fail::invalid(
            "Only the reporter may take this step.",
            "Diesen Schritt darf nur die meldende Person gehen.",
        ),
        "people" => fail::invalid(
            "Only chosen people may take this step.",
            "Diesen Schritt dürfen nur ausgewählte Personen gehen.",
        ),
        _ => fail::invalid(
            "Only project administrators may take this step.",
            "Diesen Schritt dürfen nur Projektadministratoren gehen.",
        ),
    }
}

fn exception(except: &str) -> Error {
    match except {
        "assignee" => fail::invalid(
            "The assignee may not take this step.",
            "Die zugewiesene Person darf diesen Schritt nicht gehen.",
        ),
        "reporter" => fail::invalid(
            "The reporter may not take this step.",
            "Die meldende Person darf diesen Schritt nicht gehen.",
        ),
        _ => fail::invalid(
            "Whoever took the last step may not take this one.",
            "Wer den letzten Schritt gegangen ist, darf diesen nicht gehen.",
        ),
    }
}

fn last_mover(issue: &Issue) -> Result<Option<String>> {
    let last = Activity::query()
        .filter(Activity::ISSUE_ID.eq(issue.id.get()))
        .filter(Activity::FIELD.eq("status".to_owned()))
        .order_by_desc("id")
        .first()?;
    Ok(last.map(|change| change.actor_id))
}

impl Gate {
    pub fn is_open(&self) -> bool {
        self.who == "member"
            && self.except.is_empty()
            && self.query.is_empty()
            && self.needs.is_empty()
            && self.shapes.is_empty()
            && self.assign.is_empty()
            && self.actions.is_empty()
    }

    fn names(&self, issue: &Issue) -> Result<bool> {
        let person = access::person();
        Ok(match self.who.as_str() {
            "assignee" => issue.assignee_id == Some(person),
            "reporter" => issue.reporter_id == Some(person),
            "people" => self.people.contains(&person),
            "admin" => once::of(format!("leads:{}:{person}", issue.project_id), || {
                access::may(issue.project_id, &person, Level::Admin)
            })?,
            _ => true,
        })
    }

    fn excepts(&self, issue: &Issue) -> Result<bool> {
        let whom = match self.except.as_str() {
            "assignee" => issue.assignee_id.clone(),
            "reporter" => issue.reporter_id.clone(),
            "mover" => last_mover(issue)?,
            _ => None,
        };
        Ok(whom == Some(access::person()))
    }

    fn fits(&self, issue: &Issue) -> Result<bool> {
        if self.query.is_empty() {
            return Ok(true);
        }
        let project = Project::get(Id::from(issue.project_id))?;
        rules::fits(issue, &project.key, &self.query)
    }

    pub fn admits(&self, issue: &Issue, facts: &Facts) -> Result<bool> {
        let is_except = match self.except.as_str() {
            "mover" => facts.moved_by(issue, &access::person()),
            _ => self.excepts(issue)?,
        };
        Ok(!is_except
            && self.names(issue)?
            && (self.query.is_empty() || facts.fits(issue, &self.query)))
    }

    fn unfit(&self) -> Error {
        if !self.told.is_empty() {
            return fail::invalid(&self.told, &self.told);
        }
        fail::invalid(
            &format!("This step is only for issues that fit: {}", self.query),
            &format!("Dieser Schritt gilt nur für Vorgänge mit: {}", self.query),
        )
    }

    pub fn lets_in(&self, issue: &Issue) -> Result<()> {
        if !self.names(issue)? {
            return Err(refusal(&self.who));
        }
        if self.excepts(issue)? {
            return Err(exception(&self.except));
        }
        if !self.fits(issue)? {
            return Err(self.unfit());
        }
        demand(issue, &self.needs, &[])?;
        shape::demand(issue, &self.shapes, &self.told)
    }

    pub fn pass(&self, issue: &mut Issue, changes: &mut Changes) -> Result<()> {
        self.lets_in(issue)?;
        self.hand_over(issue, changes)
    }

    fn hand_over(&self, issue: &mut Issue, changes: &mut Changes) -> Result<()> {
        let to = match self.assign.as_str() {
            "me" => Some(access::person()),
            "reporter" => issue.reporter_id.clone(),
            "nobody" => None,
            _ => return Ok(()),
        };
        let names = Names::load(issue.assignee_id.iter().chain(&to).cloned())?;
        let name = |person: &Option<String>| names.of(person.as_deref());
        changes.note("assignee", name(&issue.assignee_id), name(&to));
        if let Some(person) = &to {
            watch::add(issue.id.get(), person)?;
        }
        issue.assignee_id = to;
        Ok(())
    }
}

pub fn settle(project: i64) -> Result<()> {
    let own = own_names(project)?;
    let steps = Transition::query()
        .filter(Transition::PROJECT_ID.eq(project))
        .filter(Transition::GATE.is_not_null())
        .all()?;
    for mut step in steps {
        let Some(Json(mut gate)) = step.gate.take() else {
            continue;
        };
        let before = (gate.needs.len(), gate.shapes.len(), gate.actions.len());
        gate.shapes = shape::possible(project, gate.shapes)?;
        gate.needs
            .retain(|need| own.contains(need) || is_known(need));
        gate.actions = rules::possible(project, &gate.actions);
        if before != (gate.needs.len(), gate.shapes.len(), gate.actions.len()) {
            step.gate = (!gate.is_open()).then_some(Json(gate));
            step.update()?;
        }
    }
    Ok(())
}

fn impossible() -> Error {
    fail::invalid(
        "This condition is not possible.",
        "Diese Bedingung ist nicht möglich.",
    )
}

fn chosen(project: i64, who: &str, people: Vec<String>) -> Result<Vec<String>> {
    if who != "people" {
        return Ok(Vec::new());
    }
    if people.is_empty() || people.len() > MOST_PEOPLE {
        return Err(fail::invalid(
            "Choose one to 50 people.",
            "Bitte eine bis 50 Personen wählen.",
        ));
    }
    let mut found = Vec::new();
    for person in people {
        found.push(fields::assignee(project, &person)?);
    }
    Ok(found)
}

pub fn checked(project: i64, gate: Gate) -> Result<Gate> {
    let who = match gate.who.as_str() {
        "" => "member",
        who => who,
    };
    let mut needs = gate.needs;
    needs.sort();
    needs.dedup();
    let own = own_names(project)?;
    let known = |need: &String| own.contains(need) || is_known(need);
    let is_sound = WHO.contains(&who)
        && EXCEPT.contains(&gate.except.as_str())
        && ASSIGN.contains(&gate.assign.as_str())
        && needs.iter().all(known);
    if !is_sound {
        return Err(impossible());
    }
    let query = rules::condition(project, &gate.query)?;
    let shapes = shape::checked(project, gate.shapes)?;
    let told = match query.is_empty() && shapes.is_empty() {
        true => String::new(),
        false => input::short(&gate.told, TOLD_LETTERS)?,
    };
    Ok(Gate {
        people: chosen(project, who, gate.people)?,
        who: who.to_owned(),
        except: gate.except,
        query,
        told,
        needs,
        shapes,
        assign: gate.assign,
        actions: rules::following(project, &gate.actions)?,
    })
}
