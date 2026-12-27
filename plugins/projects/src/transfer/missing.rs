use std::collections::HashSet;

use acloud::prelude::*;

use super::kinds::Kinds;
use super::sheet::{self, Sheet};
use super::{belongings, columns, past};
use crate::planning::sprints;
use crate::project::boards;
use crate::project::change::{self, ConfigChange};
use crate::project::config;
use crate::tables::{Component, CustomField, FixVersion, Sprint};

const MOST: usize = 200;
const MOST_TYPES: usize = 20;
const TYPE_COLOR: &str = "#1a73e8";
const TYPE_ICON: &str = "task_alt";

fn names(sheet: &Sheet, field: &str, held: impl Iterator<Item = String>) -> Vec<String> {
    let mut known: HashSet<String> = held.map(|name| name.to_lowercase()).collect();
    let rows = 0..sheet.rows.len();
    let cells = rows.flat_map(|row| sheet.all(row, field));
    let names = cells.map(belongings::name);
    let new = names.filter(|name| known.insert(name.to_lowercase()));
    new.take(MOST).collect()
}

fn types(project: i64, sheet: &Sheet) -> Result<()> {
    if !sheet.is_jira() {
        return Ok(());
    }
    let kinds = Kinds::new(config::types(project)?, sheet);
    let held = std::iter::empty();
    for name in names(sheet, "type", held).into_iter().take(MOST_TYPES) {
        let row = (0..sheet.rows.len()).find(|row| sheet.read(*row, "type") == name);
        let Some(row) = row.filter(|_| !kinds.is_known(&name)) else {
            continue;
        };
        let level = kinds.of(sheet, row)?.level;
        let (icon, color) = (TYPE_ICON.to_owned(), TYPE_COLOR.to_owned());
        change::apply(
            project,
            ConfigChange::AddType {
                name,
                icon,
                color,
                level,
            },
        )?;
    }
    Ok(())
}

fn catalogue(project: i64, sheet: &Sheet) -> Result<()> {
    let held = Component::query()
        .filter(Component::PROJECT_ID.eq(project))
        .all()?;
    let held = held.into_iter().map(|component| component.name);
    for name in names(sheet, "components", held) {
        change::apply(project, ConfigChange::AddComponent { name })?;
    }
    let held = FixVersion::query()
        .filter(FixVersion::PROJECT_ID.eq(project))
        .all()?;
    let mut held: Vec<String> = held.into_iter().map(|version| version.name).collect();
    let mut new = Vec::new();
    for field in ["versions", "affected"] {
        let found = names(sheet, field, held.iter().cloned());
        held.extend(found.iter().cloned());
        new.extend(found);
    }
    for name in new {
        change::apply(
            project,
            ConfigChange::AddVersion {
                name,
                start_date: None,
                release_date: None,
                description: String::new(),
                team: None,
            },
        )?;
    }
    Ok(())
}

fn kind_of(sheet: &Sheet, title: &str) -> &'static str {
    let rows = 0..sheet.rows.len();
    let cells: Vec<&str> = rows
        .flat_map(|row| sheet.cells(row, "own"))
        .filter(|(held, _)| *held == title)
        .map(|(_, cell)| cell)
        .collect();
    if cells.iter().all(|cell| cell.parse::<f64>().is_ok()) {
        return "number";
    }
    if cells.iter().all(|cell| sheet::date(cell).is_ok()) {
        return "date";
    }
    "text"
}

fn fields(project: i64, sheet: &Sheet) -> Result<()> {
    let held = CustomField::query()
        .filter(CustomField::PROJECT_ID.eq(project))
        .all()?;
    let mut known: HashSet<String> = held.into_iter().map(|f| f.name.to_lowercase()).collect();
    for (at, title) in sheet.titles.iter().enumerate() {
        let name = belongings::name(columns::bare(title));
        if sheet.field_at(at) != Some("own") || !known.insert(name.to_lowercase()) {
            continue;
        }
        let kind = kind_of(sheet, title).to_owned();
        let options = Vec::new();
        change::apply(
            project,
            ConfigChange::AddField {
                name,
                kind,
                options,
            },
        )?;
    }
    Ok(())
}

fn times(project: i64, sheet: &Sheet) -> Result<()> {
    if boards::main(project)?.kind != "scrum" {
        return Ok(());
    }
    let held = Sprint::query()
        .filter(Sprint::PROJECT_ID.eq(project))
        .all()?;
    let known: HashSet<String> = held.into_iter().map(|s| s.name.to_lowercase()).collect();
    let mut past = past::of(sheet);
    past.retain(|one| !known.contains(&one.name.to_lowercase()));
    match past.is_empty() {
        true => Ok(()),
        false => sprints::recall(project, past),
    }
}

pub fn add(project: i64, sheet: &Sheet) -> Result<()> {
    types(project, sheet)?;
    catalogue(project, sheet)?;
    fields(project, sheet)?;
    times(project, sheet)
}
