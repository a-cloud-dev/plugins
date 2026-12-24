use std::collections::BTreeMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::gate;
use crate::issue::fields;
use crate::issue::own_values::fits;
use crate::tables::{CustomField, Issue, IssueType};
use crate::{fail, input, rich};

const HIDDEN: [&str; 9] = [
    "labels",
    "parent",
    "points",
    "startDate",
    "dueDate",
    "originalEstimate",
    "components",
    "fixVersions",
    "affectedVersions",
];
const LATER: [&str; 4] = ["parent", "comment", "worklog", "children"];

const STARTERS: [&str; 2] = ["lead", "me"];

#[acloud::data]
#[derive(Clone, Default)]
#[serde(default)]
pub struct Start {
    pub priority: Option<i32>,
    pub assignee: Option<String>,
    pub labels: Vec<String>,
    pub values: BTreeMap<String, Value>,
}

impl Start {
    fn is_plain(&self) -> bool {
        self.priority.is_none()
            && self.assignee.is_none()
            && self.labels.is_empty()
            && self.values.is_empty()
    }

    fn values_checked(&self, project: i64) -> Result<BTreeMap<String, Value>> {
        let mut held = BTreeMap::new();
        for (field, value) in self.values.iter().filter(|(_, value)| !value.is_null()) {
            let found = CustomField::find(Id::from(field.parse::<i64>().unwrap_or(0)))?;
            let found = found.filter(|own| own.project_id == project);
            fits(&found.ok_or_else(impossible)?, value)?;
            held.insert(field.clone(), value.clone());
        }
        Ok(held)
    }

    fn checked(self, project: i64) -> Result<Self> {
        let known = |name: &String| STARTERS.contains(&name.as_str());
        if !self.assignee.as_ref().is_none_or(known) {
            return Err(impossible());
        }
        Ok(Self {
            priority: self.priority.map(fields::priority).transpose()?,
            labels: fields::labels(&self.labels)?,
            values: self.values_checked(project)?,
            assignee: self.assignee,
        })
    }
}

#[acloud::data]
#[derive(Clone, Default)]
#[serde(default)]
pub struct Layout {
    pub start: Start,
    pub needs: Vec<String>,
    pub hidden: Vec<String>,
    pub template: Option<Value>,
}

impl Layout {
    fn is_plain(&self) -> bool {
        self.needs.is_empty()
            && self.hidden.is_empty()
            && self.template.is_none()
            && self.start.is_plain()
    }
}

fn impossible() -> acloud::Error {
    fail::invalid(
        "This choice of fields is not possible.",
        "Diese Auswahl von Feldern ist nicht möglich.",
    )
}

fn tidy(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names.dedup();
    names
}

fn checked(project: i64, layout: Layout) -> Result<Layout> {
    let own = gate::own_names(project)?;
    let (needs, hidden) = (tidy(layout.needs), tidy(layout.hidden));
    let needed = |name: &String| {
        !LATER.contains(&name.as_str()) && (own.contains(name) || gate::is_known(name))
    };
    let hideable = |name: &String| own.contains(name) || HIDDEN.contains(&name.as_str());
    if !needs.iter().all(needed) || !hidden.iter().all(hideable) {
        return Err(impossible());
    }
    if let Some(both) = needs.iter().find(|name| hidden.contains(name)) {
        let (english, german) = gate::names_of(both)?.unwrap_or_default();
        return Err(fail::invalid(
            &format!("{english} cannot be needed and hidden."),
            &format!("{german} kann nicht nötig und verborgen sein."),
        ));
    }
    let written = match &layout.template {
        Some(document) => !rich::plain_text(document)?.trim().is_empty(),
        None => false,
    };
    Ok(Layout {
        start: layout.start.checked(project)?,
        needs,
        hidden,
        template: layout.template.filter(|_| written),
    })
}

pub fn set(project: i64, id: i64, name: &str, layout: Layout) -> Result<()> {
    let found = IssueType::find(Id::from(id))?.filter(|kind| kind.project_id == project);
    let mut kind = found.ok_or_else(fail::not_found)?;
    let layout = checked(project, layout)?;
    kind.name = input::name(name, 60)?;
    kind.layout = (!layout.is_plain()).then_some(Json(layout));
    fail::named(
        kind.update(),
        "This name already exists.",
        "Diesen Namen gibt es schon.",
    )
    .map(drop)
}

pub fn needs(kind: i64) -> Result<Vec<String>> {
    crate::once::of(format!("needs:{kind}"), || {
        let kind = IssueType::get(Id::from(kind))?;
        Ok(kind.layout.map(|layout| layout.0.needs).unwrap_or_default())
    })
}

pub fn start(kind: i64) -> Result<Start> {
    let kind = IssueType::find(Id::from(kind))?;
    let layout = kind.and_then(|kind| kind.layout);
    Ok(layout.map(|layout| layout.0.start).unwrap_or_default())
}

pub fn complete(issue: &Issue) -> Result<()> {
    gate::demand(issue, &needs(issue.type_id)?, &[])
}
