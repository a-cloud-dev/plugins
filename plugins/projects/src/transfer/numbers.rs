use std::collections::HashSet;

use acloud::prelude::*;

use super::import::ImportPart;
use super::known::{HIGHEST, Known, old_key};
use super::sheet::Sheet;
use super::store;
use crate::fail;
use crate::issue::create;
use crate::tables::{FormerKey, Project};

const RAISED: &str = r#"UPDATE "project" SET "issue_counter" = greatest("issue_counter", $2)
    WHERE "id" = $1 AND "issue_counter" = $3 RETURNING "id""#;

pub struct Numbers {
    pub first: i64,
    own: Vec<i64>,
    known: Known,
}

struct Own {
    project: String,
    numbers: Vec<i64>,
}

fn own(sheet: &Sheet) -> Option<Own> {
    let mut project: Option<String> = None;
    let mut numbers = Vec::new();
    for row in 0..sheet.rows.len() {
        let (prefix, number) = sheet.read(row, "key").rsplit_once('-')?;
        let number: i64 = number.parse().ok()?;
        let prefix = prefix.to_uppercase();
        let is_same = project.get_or_insert_with(|| prefix.clone()) == &prefix;
        if !is_same || !(1..=HIGHEST).contains(&number) {
            return None;
        }
        numbers.push(number);
    }
    project.map(|project| Own { project, numbers })
}

fn is_free(project: i64, numbers: &HashSet<i64>) -> Result<bool> {
    let held = store::among(project, numbers)?;
    if numbers.iter().any(|number| held.contains_key(number)) {
        return Ok(false);
    }
    let former = FormerKey::query()
        .filter(FormerKey::PROJECT_ID.eq(project))
        .all()?;
    Ok(former.iter().all(|key| !numbers.contains(&key.number)))
}

fn fitting(project: &Project, sheet: &Sheet, known: &Known) -> Result<Option<Vec<i64>>> {
    let Some(own) = own(sheet) else {
        return Ok(None);
    };
    let is_home = own.project == project.key.to_uppercase();
    let mut rows = own.numbers.iter().enumerate();
    let is_continued = rows.any(|(row, number)| known.number(row) == Some(*number));
    let is_fitting = project.issue_counter == 0 || is_home || is_continued;
    let new = known.new_rows(sheet).into_iter();
    let new = new.map(|row| own.numbers[row]).collect();
    let fits = is_fitting && is_free(project.id.get(), &new)?;
    Ok(fits.then_some(own.numbers))
}

pub fn is_renumbered(project: &Project, sheet: &Sheet, known: &Known) -> Result<bool> {
    let mut rows = known.new_rows(sheet).into_iter();
    let has_keys = rows.any(|row| old_key(sheet, row).is_some());
    Ok(has_keys && fitting(project, sheet, known)?.is_none())
}

fn kept(project: &Project, sheet: &Sheet, known: &Known) -> Result<Option<Vec<i64>>> {
    let id = project.id.get();
    let Some(numbers) = fitting(project, sheet, known)? else {
        return Ok(None);
    };
    let raised: Option<(i64,)> = acloud::db::statement(RAISED)
        .bind(id)
        .bind(numbers.iter().copied().max().unwrap_or(0))
        .bind(project.issue_counter)
        .one()?;
    Ok(raised.map(|_| numbers))
}

fn begun(project: &Project, sheet: &Sheet, known: &Known) -> Result<(i64, Vec<i64>)> {
    if known.new_rows(sheet).is_empty() {
        return Ok((0, Vec::new()));
    }
    if let Some(own) = kept(project, sheet, known)? {
        return Ok((0, own));
    }
    reserved(project, sheet)
}

fn reserved(project: &Project, sheet: &Sheet) -> Result<(i64, Vec<i64>)> {
    let total = sheet.rows.len() as i64;
    let last = create::reserve_numbers(project.id.get(), total)?;
    Ok((last - total + 1, Vec::new()))
}

fn continued(
    project: &Project,
    sheet: &Sheet,
    first: i64,
    known: &Known,
) -> Result<(i64, Vec<i64>)> {
    let own = match first {
        0 => own(sheet).map_or_else(Vec::new, |own| own.numbers),
        _ => Vec::new(),
    };
    let last = own.iter().copied().max();
    let last = last.unwrap_or(first + sheet.rows.len() as i64 - 1);
    let is_unknown = own.is_empty() && first < 1;
    if is_unknown || last > project.issue_counter {
        return Err(fail::not_found());
    }
    let new = known.new_rows(sheet).into_iter();
    let new: HashSet<i64> = new.filter_map(|row| own.get(row).copied()).collect();
    match is_free(project.id.get(), &new)? {
        true => Ok((first, own)),
        false => reserved(project, sheet),
    }
}

impl Numbers {
    pub fn begin(
        project: &Project,
        sheet: &Sheet,
        known: Known,
        part: &ImportPart,
    ) -> Result<Self> {
        let (first, own) = match part.from {
            0 => begun(project, sheet, &known)?,
            _ => continued(project, sheet, part.first, &known)?,
        };
        Ok(Self { first, own, known })
    }

    pub fn of(&self, row: usize) -> i64 {
        let row = self.known.first(row);
        let own = self.known.number(row).or(self.own.get(row).copied());
        own.unwrap_or(self.first + row as i64)
    }

    pub fn known(&self) -> &Known {
        &self.known
    }

    pub fn before(&self, project: &Project, sheet: &Sheet, row: usize) -> Option<String> {
        let (prefix, number) = old_key(sheet, row)?;
        let is_same = prefix == project.key.to_uppercase() && number == self.of(row);
        (!is_same).then(|| format!("{prefix}-{number}"))
    }
}
