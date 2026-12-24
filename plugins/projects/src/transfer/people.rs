use std::collections::HashMap;

use acloud::prelude::*;

use super::sheet::Sheet;
use crate::issue::fields;
use crate::project::members;

const MOST_STRANGERS: usize = 30;

#[acloud::data]
pub struct PersonChoice {
    pub name: String,
    pub id: String,
}

pub struct People {
    project: i64,
    members: HashMap<String, Option<String>>,
    names: HashMap<String, String>,
}

fn accounts(sheet: &Sheet) -> HashMap<String, String> {
    let plain: Vec<String> = sheet
        .titles
        .iter()
        .map(|title| title.trim().to_lowercase())
        .collect();
    let mut pairs = Vec::new();
    for (at, title) in plain.iter().enumerate() {
        let of = title.strip_suffix(" id").or(title.strip_suffix("-id"));
        let named = of.and_then(|of| plain.iter().position(|other| other == of));
        if let Some(name) = named {
            pairs.push((at, name));
        }
    }
    let mut names = HashMap::new();
    for row in &sheet.rows {
        for (id, name) in &pairs {
            let of = |at: usize| row.get(at).map(str::trim).filter(|cell| !cell.is_empty());
            if let (Some(id), Some(name)) = (of(*id), of(*name)) {
                names.insert(id.to_owned(), name.to_owned());
            }
        }
    }
    names
}

impl People {
    pub fn new(project: i64, sheet: &Sheet) -> Self {
        Self {
            project,
            members: HashMap::new(),
            names: accounts(sheet),
        }
    }

    pub fn chosen(mut self, choices: &[PersonChoice]) -> Result<Self> {
        for choice in choices {
            let person = fields::assignee(self.project, &choice.id)?;
            self.members.insert(choice.name.clone(), Some(person));
        }
        Ok(self)
    }

    pub fn strangers(&mut self, sheet: &Sheet) -> Result<Vec<String>> {
        let mut counted: HashMap<Vec<String>, usize> = HashMap::new();
        for row in 0..sheet.rows.len() {
            for field in ["assignee", "reporter"] {
                let cells = sheet.all(row, field).map(|told| self.name(told).to_owned());
                let named = cells.filter(|name| !name.eq_ignore_ascii_case("unassigned"));
                *counted.entry(named.collect()).or_default() += 1;
            }
        }
        let mut told: Vec<_> = counted.into_iter().collect();
        told.sort_by(|one, other| other.1.cmp(&one.1).then_with(|| one.0.cmp(&other.0)));
        let mut found: Vec<String> = Vec::new();
        for (names, _) in told {
            let mut is_known = names.first().is_none_or(|name| found.contains(name));
            for name in &names {
                is_known = is_known || self.member(name)?.is_some();
            }
            if !is_known && found.len() < MOST_STRANGERS {
                found.extend(names.into_iter().next());
            }
        }
        Ok(found)
    }

    pub fn name<'a>(&'a self, told: &'a str) -> &'a str {
        self.names.get(told).map_or(told, String::as_str)
    }

    pub fn member(&mut self, told: &str) -> Result<Option<String>> {
        let name = self.name(told).to_owned();
        if let Some(found) = self.members.get(&name) {
            return Ok(found.clone());
        }
        let found = members::named(self.project, &name)?;
        self.members.insert(name, found.clone());
        Ok(found)
    }
}
