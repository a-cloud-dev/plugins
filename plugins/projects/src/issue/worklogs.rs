use acloud::prelude::*;

use super::load;
use crate::access::{self, Level};
use crate::names::Names;
use crate::tables::{Issue, NewWorklog, Worklog};
use crate::{dates, fail, input, signals};

const WORKLOG_LIMIT: usize = 200;

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct WorklogInput {
    pub minutes: i32,
    #[serde(default)]
    pub worked_on: Option<String>,
    #[serde(default)]
    pub note: String,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct WorklogView {
    pub id: i64,
    pub user_id: String,
    pub user_name: Option<String>,
    pub minutes: i32,
    pub worked_on: String,
    pub note: String,
}

pub fn list(issue: i64) -> Result<(Vec<WorklogView>, i64)> {
    let mut found = Worklog::query()
        .filter(Worklog::ISSUE_ID.eq(issue))
        .all()?;
    let spent = found.iter().map(|w| i64::from(w.minutes)).sum();
    found.sort_by(|a, b| (&b.worked_on, b.id).cmp(&(&a.worked_on, a.id)));
    found.truncate(WORKLOG_LIMIT);
    let names = Names::load(found.iter().map(|w| w.user_id.clone()))?;
    let views = found
        .into_iter()
        .map(|w| WorklogView {
            id: w.id.get(),
            user_name: names.get(&w.user_id),
            user_id: w.user_id,
            minutes: w.minutes,
            worked_on: w.worked_on,
            note: w.note,
        })
        .collect();
    Ok((views, spent))
}

pub fn add(issue: i64, input: &WorklogInput) -> Result<()> {
    let loaded = load(issue, Level::Member)?;
    if !(1..=1440).contains(&input.minutes) {
        return Err(fail::invalid(
            "Log between 1 minute and 24 hours.",
            "Bitte zwischen 1 Minute und 24 Stunden erfassen.",
        ));
    }
    let worked_on = match input.worked_on.as_deref() {
        Some(date) => dates::checked_date(date)?,
        None => dates::date_text(dates::now()),
    };
    Worklog::insert(NewWorklog {
        issue_id: issue,
        user_id: access::person(),
        minutes: input.minutes,
        worked_on,
        note: input::short(&input.note, 500)?,
        created_at: dates::now(),
    })?;
    let mut changed = Issue::get(loaded.issue.id)?;
    changed.remaining_estimate = changed
        .remaining_estimate
        .map(|left| (left - input.minutes).max(0));
    changed.updated_at = dates::now();
    changed.update()?;
    signals::issue_changed(&changed, &loaded.project.key)
}

pub fn remove(id: i64) -> Result<()> {
    let worklog = Worklog::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    let loaded = load(worklog.issue_id, Level::Member)?;
    let is_admin = access::level(loaded.project.id.get())? == Some(Level::Admin);
    if worklog.user_id != access::person() && !is_admin {
        return Err(fail::not_found());
    }
    Worklog::delete(worklog.id)?;
    signals::issue_changed(&loaded.issue, &loaded.project.key)
}
