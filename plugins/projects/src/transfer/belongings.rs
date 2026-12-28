use std::collections::{HashMap, HashSet};

use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::people::People;
use super::sheet::Sheet;
use super::{columns, past};
use crate::issue::own_values;
use crate::project::boards;
use crate::tables::{Component, CustomField, FixVersion, Sprint};
use crate::{dates, pairs};

const LONGEST_NAME: usize = 60;
const LONGEST_VALUE: usize = 2000;

pub fn name(cell: &str) -> String {
    let words: Vec<&str> = cell.split_whitespace().collect();
    words.join(" ").chars().take(LONGEST_NAME).collect()
}

pub struct Belongings {
    components: HashMap<String, i64>,
    versions: HashMap<String, i64>,
    sprints: HashMap<String, (i64, bool)>,
    fields: HashMap<String, CustomField>,
    has_sprints: bool,
    told: HashSet<String>,
}

#[derive(Default)]
pub struct Held {
    pub components: Vec<i64>,
    pub versions: Vec<i64>,
    pub affected: Vec<i64>,
    pub values: Vec<(i64, Value)>,
}

fn chosen(field: &CustomField, cell: &str) -> Option<String> {
    let mut options = field.options.0.iter();
    options
        .find(|option| option.to_lowercase() == cell.to_lowercase())
        .cloned()
}

fn value(
    sheet: &Sheet,
    field: &CustomField,
    cell: &str,
    people: &mut People,
) -> Result<Option<Value>> {
    let number = || cell.replace(',', ".").parse::<f64>().ok();
    Ok(match field.kind.as_str() {
        "number" => number()
            .filter(|n| n.is_finite())
            .map(|number| json!(number)),
        "date" => sheet.days.date(cell).map(|day| json!(day)),
        "select" => chosen(field, cell).map(|option| json!(option)),
        "cascade" => chosen(field, &pairs::spelled(cell)).map(|option| json!(option)),
        "multiselect" => chosen(field, cell).map(|option| json!([option])),
        "people" => people.member(cell)?.map(|person| json!([person])),
        "moment" => dates::parse_moment(cell).map(|at| json!(dates::moment_text(at))),
        "url" => Some(json!(cell)).filter(|value| own_values::fits(field, value).is_ok()),
        "user" => people.member(cell)?.map(|person| json!(person)),
        _ => {
            let text: String = cell.chars().take(LONGEST_VALUE).collect();
            Some(json!(text))
        }
    })
}

fn joined(values: &mut Vec<(i64, Value)>, field: &CustomField, new: Value) {
    let id = field.id.get();
    let Some((_, held)) = values.iter_mut().find(|(held, _)| *held == id) else {
        values.push((id, new));
        return;
    };
    if let (Some(all), Value::Array(more)) = (held.as_array_mut(), new) {
        for one in more {
            if !all.contains(&one) {
                all.push(one);
            }
        }
    }
}

impl Belongings {
    pub fn of(project: i64) -> Result<Self> {
        let components = Component::query()
            .filter(Component::PROJECT_ID.eq(project))
            .all()?;
        let versions = FixVersion::query()
            .filter(FixVersion::PROJECT_ID.eq(project))
            .all()?;
        let sprints = Sprint::query()
            .filter(Sprint::PROJECT_ID.eq(project))
            .all()?;
        let fields = CustomField::query()
            .filter(CustomField::PROJECT_ID.eq(project))
            .all()?;
        Ok(Self {
            components: components
                .into_iter()
                .map(|one| (one.name.to_lowercase(), one.id.get()))
                .collect(),
            versions: versions
                .into_iter()
                .map(|one| (one.name.to_lowercase(), one.id.get()))
                .collect(),
            sprints: sprints
                .into_iter()
                .map(|one| {
                    let is_over = one.state == "closed";
                    (one.name.to_lowercase(), (one.id.get(), is_over))
                })
                .collect(),
            fields: fields
                .into_iter()
                .map(|one| (one.name.to_lowercase(), one))
                .collect(),
            has_sprints: boards::main(project)?.kind == "scrum",
            told: HashSet::new(),
        })
    }

    pub fn is_new(&mut self, what: String) -> bool {
        self.told.insert(what)
    }

    pub fn sprint(&self, sheet: &Sheet, row: usize, is_done: bool) -> (Option<i64>, Vec<String>) {
        let mut names = past::names(sheet, row);
        let Some(last) = names.pop() else {
            return (None, Vec::new());
        };
        if !self.has_sprints {
            return (None, vec!["Sprint".to_owned()]);
        }
        match self.sprints.get(&last.to_lowercase()) {
            Some((_, true)) if !is_done => (None, Vec::new()),
            Some((id, _)) => (Some(*id), Vec::new()),
            None => (None, vec![last]),
        }
    }

    pub fn read(
        &self,
        sheet: &Sheet,
        people: &mut People,
        row: usize,
    ) -> Result<(Held, Vec<String>)> {
        let mut held = Held::default();
        let mut unknown = Vec::new();
        let mut find = |field: &str, known: &HashMap<String, i64>| {
            let mut found: Vec<i64> = Vec::new();
            for cell in sheet.all(row, field) {
                match known.get(&name(cell).to_lowercase()) {
                    Some(id) if found.contains(id) => {}
                    Some(id) => found.push(*id),
                    None => unknown.push(cell.to_owned()),
                }
            }
            found
        };
        held.components = find("components", &self.components);
        held.versions = find("versions", &self.versions);
        held.affected = find("affected", &self.versions);
        for (title, cell) in sheet.cells(row, "own") {
            let title = name(columns::bare(title));
            let Some(field) = self.fields.get(&title.to_lowercase()) else {
                unknown.push(title);
                continue;
            };
            match value(sheet, field, cell, people)? {
                Some(value) => joined(&mut held.values, field, value),
                None => unknown.push(format!("{title}: {cell}")),
            }
        }
        Ok((held, unknown))
    }
}
