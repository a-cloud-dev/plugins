use std::collections::BTreeSet;

use acloud::prelude::*;

use super::super::ast::{Field, Func, Op, Value};
use super::super::values::{category_of, number_of, people_of, priority_of, text_of};
use super::leaf::{Leaf, words};
use super::scope::Named;
use super::{Clauses, keys, measured, nested, pairs, ties, versions};
use crate::access;

impl Leaf<'_> {
    fn named(&self, named: Named, values: &[Value]) -> Result<BTreeSet<String>> {
        let mut names = Vec::new();
        let mut found = BTreeSet::new();
        for value in values {
            let Value::Func(func, arguments) = value else {
                names.push(text_of(value)?.to_lowercase());
                continue;
            };
            found.extend(match (&named, func) {
                (Named::Type, Func::SubTaskTypes) => {
                    self.scope.ids(Named::Level, &levels(&["2"]))?
                }
                (Named::Type, Func::StandardTypes) => {
                    self.scope.ids(Named::Level, &levels(&["0", "1"]))?
                }
                (Named::Component, Func::ComponentsLed) => {
                    self.scope.ids(Named::ComponentLead, &led(arguments)?)?
                }
                (Named::Project, Func::ProjectsLed) => {
                    self.scope.ids(Named::ProjectLead, &led(arguments)?)?
                }
                (Named::Project, Func::ProjectsWithRole) => self.scope.held(arguments)?,
                _ => {
                    text_of(value)?;
                    BTreeSet::new()
                }
            });
        }
        if matches!(named, Named::Status) {
            let paired = pairs::found(self.scope, &names)?;
            found.extend(paired.iter().map(|status| status.id.to_string()));
        }
        found.extend(self.scope.ids(named, &names)?);
        Ok(found)
    }

    pub fn listed(&self, field: Field, values: &[Value]) -> Result<Clauses> {
        let (slot, set) = match field {
            Field::Project => ("project", self.named(Named::Project, values)?),
            Field::Type => ("type", self.named(Named::Type, values)?),
            Field::Status => ("status", self.named(Named::Status, values)?),
            Field::Security => ("security", self.named(Named::Security, values)?),
            Field::Team => ("team", self.named(Named::Team, values)?),
            Field::Component => ("component", self.named(Named::Component, values)?),
            Field::FixVersion => ("fixversion", versions::found(self.scope, values)?),
            Field::AffectedVersion => ("affected", versions::found(self.scope, values)?),
            Field::Voter => ("id", keys::voted(values)?),
            Field::LoggedBy => ("id", measured::logged_by(&people(values)?)?),
            Field::LinkType => ("id", ties::tied(values)?),
            Field::Filter => ("id", nested::found(self.scope, values)?),
            Field::Key => ("id", keys::keys(self.scope, values)?),
            Field::Parent => ("parent", self.scope.issues(&words(values)?)?),
            Field::Labels => ("label", words(values)?.into_iter().collect()),
            Field::StatusCategory => ("status", self.categories(values)?),
            Field::Sprint => ("sprint", self.sprints(values)?),
            Field::Priority => ("priority", priorities(values)?),
            Field::Reporter => ("reporter", people(values)?),
            Field::Watcher => ("watcher", people(values)?),
            _ => ("assignee", people(values)?),
        };
        Ok(self.set(slot, set))
    }

    pub fn heights(&self, op: Op, values: &[Value]) -> Result<Clauses> {
        let mut found = BTreeSet::new();
        for value in values {
            let at = number_of(value)?;
            let fits = |level: &i32| {
                let height = f64::from(1 - level);
                match op {
                    Op::Gt => height > at,
                    Op::Ge => height >= at,
                    Op::Lt => height < at,
                    Op::Le => height <= at,
                    _ => (height - at).abs() < f64::EPSILON,
                }
            };
            found.extend((0..=2).filter(fits).map(|level| level.to_string()));
        }
        let found: Vec<String> = found.into_iter().collect();
        Ok(self.set("type", self.scope.ids(Named::Level, &found)?))
    }

    fn categories(&self, values: &[Value]) -> Result<BTreeSet<String>> {
        let mut found = Vec::new();
        for value in values {
            found.push(category_of(text_of(value)?)?.to_owned());
        }
        self.scope.ids(Named::Category, &found)
    }

    fn sprints(&self, values: &[Value]) -> Result<BTreeSet<String>> {
        let mut names = Vec::new();
        let mut states = Vec::new();
        for value in values {
            match value {
                Value::Func(Func::OpenSprints, _) => states.push("active".to_owned()),
                Value::Func(Func::FutureSprints, _) => states.push("planned".to_owned()),
                Value::Func(Func::ClosedSprints, _) => states.push("closed".to_owned()),
                other => names.push(text_of(other)?.to_lowercase()),
            }
        }
        let mut found = self.scope.ids(Named::Sprint, &names)?;
        found.extend(self.scope.ids(Named::SprintState, &states)?);
        Ok(found)
    }
}

fn priorities(values: &[Value]) -> Result<BTreeSet<String>> {
    values
        .iter()
        .map(|value| Ok(priority_of(text_of(value)?)?.to_string()))
        .collect()
}

fn people(values: &[Value]) -> Result<BTreeSet<String>> {
    let mut found = BTreeSet::new();
    for value in values {
        found.extend(people_of(value)?);
    }
    Ok(found)
}

fn levels(levels: &[&str]) -> Vec<String> {
    levels.iter().map(|level| (*level).to_owned()).collect()
}

fn led(arguments: &[String]) -> Result<Vec<String>> {
    match arguments.first() {
        Some(name) => Ok(people_of(&Value::Text(name.clone()))?),
        None => Ok(vec![access::person()]),
    }
}
