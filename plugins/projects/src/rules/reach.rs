use std::collections::HashMap;

use acloud::prelude::*;

use crate::access::{self, Level};
use crate::fail;
use crate::tables::{NewRuleProject, Project, Rule, RuleProject, Status};

const MOST_PROJECTS: usize = 50;

pub fn others(rules: &[i64]) -> Result<HashMap<i64, Vec<i64>>> {
    let mut found: HashMap<i64, Vec<i64>> = HashMap::new();
    if rules.is_empty() {
        return Ok(found);
    }
    let held = RuleProject::query()
        .filter(RuleProject::RULE_ID.is_in(rules.to_vec()))
        .order_by("project_id")
        .all()?;
    for one in held {
        found.entry(one.rule_id).or_default().push(one.project_id);
    }
    Ok(found)
}

pub fn from_elsewhere(project: i64) -> Result<Vec<Rule>> {
    let held = RuleProject::query()
        .filter(RuleProject::PROJECT_ID.eq(project))
        .all()?;
    if held.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<Id> = held.iter().map(|one| Id::from(one.rule_id)).collect();
    Rule::query()
        .filter(Rule::ID.is_in(ids))
        .order_by("id")
        .all()
}

pub fn of(rule: &Rule) -> Result<Vec<i64>> {
    let mut projects = Vec::new();
    if access::may(rule.project_id, &rule.created_by, Level::Member)? {
        projects.push(rule.project_id);
    }
    let id = rule.id.get();
    for other in others(&[id])?.remove(&id).unwrap_or_default() {
        if access::may(other, &rule.created_by, Level::Admin)? {
            projects.push(other);
        }
    }
    Ok(projects)
}

pub fn wanted(home: i64, projects: &[i64], kept: &[i64]) -> Result<Vec<i64>> {
    let mut projects = projects.to_vec();
    projects.sort_unstable();
    projects.dedup();
    projects.retain(|project| *project != home);
    if projects.len() > MOST_PROJECTS {
        return Err(fail::invalid(
            "A rule holds for at most 50 other projects.",
            "Eine Regel gilt für höchstens 50 weitere Projekte.",
        ));
    }
    for project in projects.iter().filter(|one| !kept.contains(one)) {
        access::require(*project, Level::Admin)?;
    }
    Ok(projects)
}

pub fn set(rule: i64, projects: &[i64]) -> Result<()> {
    let held = RuleProject::query()
        .filter(RuleProject::RULE_ID.eq(rule))
        .all()?;
    for one in &held {
        if !projects.contains(&one.project_id) {
            RuleProject::delete(one.id)?;
        }
    }
    for project in projects {
        if held.iter().all(|one| one.project_id != *project) {
            RuleProject::insert(NewRuleProject {
                rule_id: rule,
                project_id: *project,
            })?;
        }
    }
    Ok(())
}

pub fn leave(rule: i64, project: i64) -> Result<()> {
    access::require(project, Level::Admin)?;
    let held = RuleProject::query()
        .filter(RuleProject::RULE_ID.eq(rule))
        .filter(RuleProject::PROJECT_ID.eq(project))
        .first()?
        .ok_or_else(fail::not_found)?;
    RuleProject::delete(held.id)
}

pub fn status_in(project: i64, status: i64) -> Result<Option<i64>> {
    let Some(meant) = Status::find(Id::from(status))? else {
        return Ok(None);
    };
    if meant.project_id == project {
        return Ok(Some(status));
    }
    let name = meant.name.to_lowercase();
    let there = Status::query()
        .filter(Status::PROJECT_ID.eq(project))
        .all()?;
    let same = there.iter().find(|one| one.name.to_lowercase() == name);
    Ok(same.map(|one| one.id.get()))
}

pub fn name_of(project: i64) -> Result<String> {
    if access::level(project)?.is_none() {
        return Ok(String::new());
    }
    Ok(Project::get(Id::from(project))?.name)
}
