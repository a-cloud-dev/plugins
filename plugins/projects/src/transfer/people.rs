use std::collections::HashMap;

use acloud::prelude::*;

use super::sheet::Sheet;
use super::{columns, work};
use crate::issue::fields;
use crate::project::members;
use crate::tables::CustomField;

const PERSONAL: [&str; 2] = ["user", "people"];
const MOST_STRANGERS: usize = 30;

#[acloud::data]
#[derive(Clone)]
pub struct PersonChoice {
    pub name: String,
    pub id: String,
}

pub struct People {
    project: i64,
    members: HashMap<String, Option<String>>,
    names: HashMap<String, String>,
    are_all_told: bool,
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
            are_all_told: false,
        }
    }

    pub fn chosen(mut self, choices: &[PersonChoice]) -> Result<Self> {
        for choice in choices {
            let person = fields::assignee(self.project, &choice.id)?;
            self.members.insert(choice.name.clone(), Some(person));
        }
        Ok(self)
    }

    pub fn told(mut self, choices: &[PersonChoice]) -> Self {
        for PersonChoice { name, id } in choices {
            let person = (!id.is_empty()).then(|| id.clone());
            self.members.insert(name.clone(), person);
        }
        self.are_all_told = true;
        self
    }

    pub fn everybody(mut self, sheet: &Sheet, fields: &[CustomField]) -> Result<Vec<PersonChoice>> {
        let of_people = fields
            .iter()
            .filter(|field| PERSONAL.contains(&field.kind.as_str()));
        let of_people: Vec<&str> = of_people.map(|field| field.name.as_str()).collect();
        for row in 0..sheet.rows.len() {
            for field in ["assignee", "reporter"] {
                for name in sheet.all(row, field) {
                    self.member(name)?;
                }
            }
            for (title, name) in sheet.cells(row, "own") {
                if of_people
                    .iter()
                    .any(|own| own.eq_ignore_ascii_case(columns::bare(title)))
                {
                    self.member(name)?;
                }
            }
            for cell in sheet.all(row, "work").take(work::MOST) {
                if let Some(who) = work::who(cell) {
                    self.member(who)?;
                }
            }
        }
        let members = self.members.into_iter();
        let choice = |(name, id): (String, Option<String>)| PersonChoice {
            name,
            id: id.unwrap_or_default(),
        };
        Ok(members.map(choice).collect())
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
        if self.are_all_told {
            return Ok(None);
        }
        let found = members::named(self.project, &name)?;
        self.members.insert(name, found.clone());
        Ok(found)
    }
}
