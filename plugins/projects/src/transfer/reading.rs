use std::collections::HashMap;

use acloud::prelude::*;

use super::belongings::{Belongings, Held};
use super::draft;
use super::import::ImportNote;
use super::kinds::Kinds;
use super::numbers::Numbers;
use super::people::People;
use super::sheet::Sheet;
use super::stages::{self, StageChoice, plain_name};
use super::store::{self, Ready};
use super::{files, losses, said, work};
use crate::issue::{create, resolution};
use crate::tables::{NewIssue, Project, Status};
use crate::{dates, fail};

pub struct Reading<'a> {
    pub project: &'a Project,
    pub sheet: Sheet,
    pub kinds: Kinds,
    pub numbers: Numbers,
    pub statuses: Vec<Status>,
    pub stages: Vec<StageChoice>,
    pub starts: HashMap<i64, Status>,
    pub people: People,
    pub belongings: Belongings,
    pub is_trusted: bool,
    pub notes: Vec<ImportNote>,
}

impl Reading<'_> {
    pub fn note(&mut self, row: usize, english: &str, german: &str) {
        let message = fail::invalid(english, german).message().to_owned();
        self.notes.push(ImportNote {
            row: self.sheet.line(row),
            message,
        });
    }

    fn absent(&mut self, row: usize, name: &str) {
        self.note(
            row,
            &format!("“{name}” is not a member and was left out."),
            &format!("„{name}“ ist kein Mitglied und wurde weggelassen."),
        );
    }

    fn person(&mut self, row: usize) -> Result<Option<String>> {
        let names: Vec<String> = self
            .sheet
            .all(row, "assignee")
            .filter(|name| !name.eq_ignore_ascii_case("unassigned"))
            .map(str::to_owned)
            .collect();
        for name in &names {
            if let Some(found) = self.people.member(name)? {
                return Ok(Some(found));
            }
        }
        if let Some(name) = names.first() {
            self.absent(row, name);
        }
        Ok(None)
    }

    fn reporter(&mut self, row: usize) -> Result<Option<String>> {
        let name = self.sheet.read(row, "reporter").to_owned();
        if name.is_empty() {
            return Ok(None);
        }
        let found = self.people.member(&name)?;
        if found.is_none() && self.belongings.is_new(format!("reporter {name}")) {
            self.absent(row, &name);
        }
        Ok(found)
    }

    fn day(&self, row: usize, name: &str) -> Result<Option<String>> {
        let text = self.sheet.read(row, name).to_owned();
        if text.is_empty() {
            return Ok(None);
        }
        match self.sheet.days.date(&text) {
            None if !self.sheet.is_lenient() => dates::checked_date(&text).map(Some),
            day => Ok(day),
        }
    }

    fn start(&mut self, kind: i64) -> Result<Status> {
        if let Some(status) = self.starts.get(&kind) {
            return Ok(status.clone());
        }
        let status = create::start_status(self.project.id.get(), Some(kind), None)?;
        self.starts.insert(kind, status.clone());
        Ok(status)
    }

    fn status(&mut self, row: usize, start: &Status) -> Status {
        if !self.sheet.read(row, "completed").is_empty() {
            return stages::alike(&self.statuses, "done", start).clone();
        }
        let name = self.sheet.read(row, "status").to_owned();
        if let Some(chosen) = stages::chosen(&self.statuses, &self.stages, &name) {
            return chosen.clone();
        }
        let exact = |status: &&Status| plain_name(&status.name) == plain_name(&name);
        let alike = |status: &&Status| stages::is_same(&status.name, &name);
        let mut held = self.statuses.iter();
        let known = held
            .find(exact)
            .or_else(|| self.statuses.iter().find(alike));
        if let Some(status) = known {
            return status.clone();
        }
        let used = stages::alike(&self.statuses, &name, start).clone();
        if !name.is_empty() && !stages::is_plain(&name) {
            self.note(
                row,
                &format!(
                    "The project has no status “{name}”, “{}” was used.",
                    used.name
                ),
                &format!(
                    "Das Projekt hat keinen Status „{name}“, verwendet wurde „{}“.",
                    used.name
                ),
            );
        }
        used
    }

    fn kind(&mut self, row: usize) -> Result<(i64, i32)> {
        let name = self.sheet.read(row, "type").to_owned();
        let kind = self.kinds.of(&self.sheet, row)?;
        let (id, level, used) = (kind.id.get(), kind.level, kind.name.clone());
        if !self.kinds.is_known(&name) {
            self.note(
                row,
                &format!("The project has no type “{name}”, “{used}” was used."),
                &format!("Das Projekt hat keinen Typ „{name}“, verwendet wurde „{used}“."),
            );
        }
        Ok((id, level))
    }

    pub fn order(&self) -> Vec<(i32, usize)> {
        let level = |row| self.kinds.of(&self.sheet, row).map_or(0, |kind| kind.level);
        let rows = 0..self.sheet.rows.len();
        let mut order: Vec<_> = rows.map(|row| (level(row), row)).collect();
        order.sort_unstable();
        order
    }

    fn priority(&mut self, row: usize) -> Result<Option<i32>> {
        let text = self.sheet.read(row, "priority").to_owned();
        match draft::priority_of(&text) {
            Err(_) if self.sheet.is_lenient() => {
                self.note(
                    row,
                    &format!("The priority “{text}” is not known, “Medium” was used."),
                    &format!("Die Priorität „{text}“ ist nicht bekannt, verwendet wurde „Mittel“."),
                );
                Ok(None)
            }
            found => found,
        }
    }

    fn dated(&self, row: usize, issue: &mut NewIssue) {
        let at = |name: &str| self.sheet.days.moment(self.sheet.read(row, name));
        let now = self.sheet.days.now;
        issue.created_at = at("created").unwrap_or(now);
        issue.updated_at = at("updated").unwrap_or(now).max(issue.created_at);
        let ended = at("resolved").or_else(|| at("completed"));
        let ended = ended.unwrap_or(issue.updated_at).max(issue.created_at);
        issue.resolved_at = issue.resolved_at.map(|_| ended);
        let brought = resolution::brought(self.sheet.read(row, "resolution"));
        issue.resolution = issue
            .resolution
            .take()
            .map(|usual| brought.unwrap_or(usual));
    }

    fn held(&mut self, row: usize) -> Result<Held> {
        let (held, unknown) = self.belongings.read(&self.sheet, &mut self.people, row)?;
        self.missed(row, unknown);
        Ok(held)
    }

    fn missed(&mut self, row: usize, unknown: Vec<String>) {
        for name in unknown {
            if self.belongings.is_new(name.clone()) {
                self.note(
                    row,
                    &format!("The project does not have “{name}”, it was left out."),
                    &format!("Das Projekt kennt „{name}“ nicht, es wurde weggelassen."),
                );
            }
        }
    }

    pub fn issue(&mut self, row: usize) -> Result<Ready> {
        let project = self.project.id.get();
        let (kind, level) = self.kind(row)?;
        let mut draft = draft::of(&self.sheet, row, kind)?;
        draft.due_date = self.day(row, "due")?;
        draft.start_date = self.day(row, "start")?;
        draft.priority = self.priority(row)?;
        let start = self.start(draft.type_id)?;
        create::plain(project, &draft, &start)?;
        draft.assignee_id = Some(self.person(row)?);
        let status = self.status(row, &start);
        let is_done = status.category == "done";
        let (sprint, unknown) = self.belongings.sprint(&self.sheet, row, is_done);
        self.missed(row, unknown);
        draft.sprint_id = sprint;
        let mut issue = create::plain(project, &draft, &status)?;
        self.dated(row, &mut issue);
        issue.number = self.numbers.of(row);
        issue.old_key = self.numbers.before(self.project, &self.sheet, row);
        issue.remaining_estimate = draft::minutes(&self.sheet, row, "remaining");
        if let Some(reporter) = self.reporter(row)? {
            issue.reporter_id = Some(reporter);
        }
        let line = self.sheet.line(row);
        let lost = losses::of_row(&self.sheet, row);
        self.notes
            .extend(lost.iter().map(|loss| losses::note(line, loss)));
        Ok(Ready {
            files: files::read(&self.sheet, row),
            row,
            level,
            start: start.id.get(),
            comments: said::read(&self.sheet, &self.people, row),
            work: work::read(&self.sheet, &mut self.people, row, self.is_trusted)?,
            held: self.held(row)?,
            issue,
        })
    }

    pub fn numbered(&self, key: &str) -> Option<i64> {
        if let Some(row) = self.kinds.keyed(key) {
            return Some(self.numbers.of(row));
        }
        let (project, number) = key.rsplit_once('-')?;
        let is_here = project.eq_ignore_ascii_case(&self.project.key);
        number.parse().ok().filter(|_| is_here)
    }

    fn number_of(&self, row: usize, key: &str) -> Option<i64> {
        let above = self.kinds.row_of(&self.sheet, row);
        let number = above.map(|above| self.numbers.of(above));
        number.or_else(|| self.numbered(key))
    }

    fn parent_shown(&self, row: usize, key: &str) -> String {
        let above = self.kinds.row_of(&self.sheet, row);
        let named = above.map(|above| self.sheet.read(above, "key"));
        let named = named.filter(|name| !name.is_empty());
        named.map_or_else(|| key.to_uppercase(), str::to_owned)
    }

    pub fn connect(&mut self, ready: &mut [Ready]) -> Result<()> {
        let wanted: Vec<(String, Option<i64>)> = ready
            .iter()
            .map(|one| {
                let key = Kinds::parent_key(&self.sheet, one.row);
                let number = self.number_of(one.row, &key);
                (key, number)
            })
            .collect();
        let numbers = wanted.iter().filter_map(|(_, number)| *number).collect();
        let found = store::among(self.project.id.get(), &numbers)?;
        for (one, (key, number)) in ready.iter_mut().zip(&wanted) {
            let parent = number.and_then(|number| found.get(&number)).filter(|held| {
                let level = self.kinds.level(held.kind);
                level.is_some_and(|level| level + 1 == one.level)
            });
            one.issue.parent_id = parent.map(|held| held.id);
            if !key.is_empty() && parent.is_none() {
                let shown = self.parent_shown(one.row, key);
                self.note(
                    one.row,
                    &format!("The parent “{shown}” is not here or does not fit, it was left out."),
                    &format!("Der Elternvorgang „{shown}“ ist nicht da oder passt nicht, er wurde weggelassen."),
                );
            }
        }
        Ok(())
    }
}
