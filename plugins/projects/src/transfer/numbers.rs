use std::collections::HashSet;

use acloud::prelude::*;

use super::import::ImportPart;
use super::sheet::Sheet;
use super::store;
use crate::fail;
use crate::issue::{create, parse_key};
use crate::tables::{FormerKey, Project};

const HIGHEST: i64 = 10_000_000;
const LONGEST_PREFIX: usize = 20;

const RAISED: &str = r#"UPDATE "project" SET "issue_counter" = greatest("issue_counter", $2)
    WHERE "id" = $1 AND "issue_counter" = $3 RETURNING "id""#;

pub struct Numbers {
    pub first: i64,
    own: Vec<i64>,
}

struct Own {
    project: String,
    numbers: Vec<i64>,
}

fn own(sheet: &Sheet) -> Option<Own> {
    let mut project: Option<String> = None;
    let mut seen = HashSet::new();
    let mut numbers = Vec::new();
    for row in 0..sheet.rows.len() {
        let (prefix, number) = sheet.read(row, "key").rsplit_once('-')?;
        let number: i64 = number.parse().ok()?;
        let prefix = prefix.to_uppercase();
        let is_same = project.get_or_insert_with(|| prefix.clone()) == &prefix;
        if !is_same || !(1..=HIGHEST).contains(&number) || !seen.insert(number) {
            return None;
        }
        numbers.push(number);
    }
    project.map(|project| Own { project, numbers })
}

fn is_free(project: i64, numbers: &[i64]) -> Result<bool> {
    let (Some(least), Some(most)) = (numbers.iter().min(), numbers.iter().max()) else {
        return Ok(true);
    };
    let held = store::held(project, *least, *most)?;
    if numbers.iter().any(|number| held.contains_key(number)) {
        return Ok(false);
    }
    let former = FormerKey::query()
        .filter(FormerKey::PROJECT_ID.eq(project))
        .all()?;
    Ok(former.iter().all(|key| !numbers.contains(&key.number)))
}

fn fitting(project: &Project, sheet: &Sheet) -> Result<Option<Vec<i64>>> {
    let Some(own) = own(sheet) else {
        return Ok(None);
    };
    let is_home = own.project == project.key.to_uppercase();
    let is_fitting = project.issue_counter == 0 || is_home;
    let fits = is_fitting && is_free(project.id.get(), &own.numbers)?;
    Ok(fits.then_some(own.numbers))
}

fn old_key(sheet: &Sheet, row: usize) -> Option<(String, i64)> {
    let mut told = ["key", "id"].into_iter().map(|name| sheet.read(row, name));
    let found = told.find_map(parse_key);
    found.filter(|(project, number)| project.len() <= LONGEST_PREFIX && *number <= HIGHEST)
}

pub fn is_renumbered(project: &Project, sheet: &Sheet) -> Result<bool> {
    let mut rows = 0..sheet.rows.len();
    let has_keys = rows.any(|row| old_key(sheet, row).is_some());
    Ok(has_keys && fitting(project, sheet)?.is_none())
}

fn kept(project: &Project, sheet: &Sheet) -> Result<Option<Vec<i64>>> {
    let id = project.id.get();
    let Some(numbers) = fitting(project, sheet)? else {
        return Ok(None);
    };
    let raised: Option<(i64,)> = acloud::db::statement(RAISED)
        .bind(id)
        .bind(numbers.iter().copied().max().unwrap_or(0))
        .bind(project.issue_counter)
        .one()?;
    Ok(raised.map(|_| numbers))
}

impl Numbers {
    pub fn begin(project: &Project, sheet: &Sheet, part: &ImportPart) -> Result<Self> {
        let total = sheet.rows.len() as i64;
        if part.from == 0 {
            if let Some(own) = kept(project, sheet)? {
                return Ok(Self { first: 0, own });
            }
            let first = create::reserve_numbers(project.id.get(), total)? - total + 1;
            return Ok(Self {
                first,
                own: Vec::new(),
            });
        }
        let own = match part.first {
            0 => own(sheet).map_or_else(Vec::new, |own| own.numbers),
            _ => Vec::new(),
        };
        let last = own.iter().copied().max();
        let last = last.unwrap_or(part.first + total - 1);
        let is_unknown = own.is_empty() && part.first < 1;
        if is_unknown || last > project.issue_counter {
            return Err(fail::not_found());
        }
        Ok(Self {
            first: part.first,
            own,
        })
    }

    pub fn of(&self, row: usize) -> i64 {
        let own = self.own.get(row).copied();
        own.unwrap_or(self.first + row as i64)
    }

    pub fn before(&self, project: &Project, sheet: &Sheet, row: usize) -> Option<String> {
        let (prefix, number) = old_key(sheet, row)?;
        let is_same = prefix == project.key.to_uppercase() && number == self.of(row);
        (!is_same).then(|| format!("{prefix}-{number}"))
    }
}
