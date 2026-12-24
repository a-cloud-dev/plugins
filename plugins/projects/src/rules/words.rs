use acloud::prelude::*;

use super::Turn;
use super::lookup::split;
use crate::dates;
use crate::issue::{Loaded, catalogue};
use crate::names::Names;
use crate::tables::{Component, FixVersion, Issue, IssueType, Project, Sprint, Status};

const PRIORITIES: [&str; 5] = ["Lowest", "Low", "Medium", "High", "Highest"];

fn components(issue: &Issue) -> Result<String> {
    let mut names = Vec::new();
    for id in catalogue::components_of(issue.id.get())? {
        names.extend(Component::find(Id::from(id))?.map(|found| found.name));
    }
    Ok(names.join(", "))
}

fn versions(issue: &Issue) -> Result<String> {
    let mut names = Vec::new();
    for id in catalogue::versions_of(issue.id.get())? {
        names.extend(FixVersion::find(Id::from(id))?.map(|found| found.name));
    }
    Ok(names.join(", "))
}

fn parent(issue: &Issue) -> Result<String> {
    let Some(id) = issue.parent_id else {
        return Ok(String::new());
    };
    let Some(parent) = Issue::find(Id::from(id))? else {
        return Ok(String::new());
    };
    let project = Project::get(Id::from(parent.project_id))?;
    Ok(format!("{}-{}", project.key, parent.number))
}

fn person(id: Option<&str>) -> Result<String> {
    let names = Names::load(id.map(str::to_owned))?;
    Ok(names.of(id).unwrap_or_default())
}

fn sprint(issue: &Issue) -> Result<String> {
    let found = match issue.sprint_id {
        Some(id) => Sprint::find(Id::from(id))?,
        None => None,
    };
    Ok(found.map(|sprint| sprint.name).unwrap_or_default())
}

impl Turn<'_> {
    pub fn value(&self, loaded: &Loaded, word: &str) -> Result<Option<String>> {
        let Loaded { issue, project } = loaded;
        Ok(Some(match word {
            "key" => format!("{}-{}", project.key, issue.number),
            "summary" => issue.summary.clone(),
            "description" => issue.description_text.clone(),
            "project" => project.name.clone(),
            "status" => Status::get(Id::from(issue.status_id))?.name,
            "type" => IssueType::get(Id::from(issue.type_id))?.name,
            "priority" => {
                let at = usize::try_from(issue.priority - 1).unwrap_or_default();
                PRIORITIES.get(at).copied().unwrap_or_default().to_owned()
            }
            "assignee" => person(issue.assignee_id.as_deref())?,
            "reporter" => person(issue.reporter_id.as_deref())?,
            "initiator" => person(Some(self.by).filter(|by| !by.is_empty()))?,
            "due" => issue.due_date.clone().unwrap_or_default(),
            "start" => issue.start_date.clone().unwrap_or_default(),
            "points" => issue.points.map(|n| n.to_string()).unwrap_or_default(),
            "labels" => issue.labels.0.join(", "),
            "resolution" => issue.resolution.clone().unwrap_or_default(),
            "components" => components(issue)?,
            "versions" => versions(issue)?,
            "sprint" => sprint(issue)?,
            "parent" => parent(issue)?,
            "today" => dates::date_text(dates::now()),
            "rule" => self.name.to_owned(),
            word if word.starts_with("call.") => {
                let name = word.trim_start_matches("call.");
                let told = self.told.and_then(|told| told.get(name));
                told.cloned().unwrap_or_default()
            }
            _ => return self.computed(loaded, word),
        }))
    }

    pub fn filled(
        &self,
        loaded: &Loaded,
        text: &str,
        written: fn(&str) -> String,
    ) -> Result<String> {
        let mut out = String::new();
        let mut rest = text;
        while let Some((before, after)) = rest.split_once('{') {
            out.push_str(before);
            let word = split(after);
            let value = match word {
                Some((word, _)) => self.value(loaded, word)?,
                None => None,
            };
            if let (Some((_, behind)), Some(value)) = (word, value) {
                out.push_str(&written(&value));
                rest = behind;
            } else {
                out.push('{');
                rest = after;
            }
        }
        out.push_str(rest);
        Ok(out)
    }
}
