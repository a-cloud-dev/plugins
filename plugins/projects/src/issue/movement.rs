use acloud::prelude::*;

use super::{Loaded, fields, history, load, resolution};
use crate::access::{self, Level};
use crate::input::nullable;
use crate::project::{config, workflow};
use crate::tables::{Board, BoardColumn, ColumnStatus, Issue, Sprint, Status};
use crate::{dates, fail, rank, rules, signals};

#[acloud::data]
#[derive(Default, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct MoveTo {
    pub status_id: Option<i64>,
    pub column_id: Option<i64>,
    #[serde(deserialize_with = "nullable")]
    pub sprint_id: Option<Option<i64>>,
    pub before_id: Option<i64>,
    pub after_id: Option<i64>,
}

struct Entered {
    status: Status,
    step: String,
    actions: Vec<rules::Action>,
}

fn set_status(
    issue: &mut Issue,
    to: i64,
    changes: &mut history::Changes,
) -> Result<Option<Entered>> {
    if issue.status_id == to {
        return Ok(None);
    }
    let target = crate::project::statuses::one(issue.project_id, to)?;
    let way = workflow::way(issue, to)?;
    let mut actions = Vec::new();
    if let Some(gate) = way.gate {
        gate.pass(issue, changes)?;
        actions = gate.actions;
    }
    let old = Status::get(Id::from(issue.status_id))?;
    changes.note("status", Some(old.name), Some(target.name.clone()));
    let done = target.category == "done";
    let held = issue.resolution.clone().filter(|_| done);
    let resolution = held.or_else(|| resolution::usual(done));
    changes.note("resolution", issue.resolution.clone(), resolution.clone());
    issue.resolution = resolution;
    issue.resolved_at = done.then(|| issue.resolved_at.unwrap_or_else(dates::now));
    issue.status_id = to;
    Ok(Some(Entered {
        status: target,
        step: way.name,
        actions,
    }))
}

fn sprint_name(id: Option<i64>) -> Result<Option<String>> {
    match id {
        Some(id) => Ok(Sprint::find(Id::from(id))?.map(|s| s.name)),
        None => Ok(None),
    }
}

fn set_sprint(issue: &mut Issue, to: Option<i64>, changes: &mut history::Changes) -> Result<()> {
    if issue.sprint_id == to {
        return Ok(());
    }
    if let Some(id) = to {
        fields::sprint(issue.project_id, id)?;
    }
    changes.note("sprint", sprint_name(issue.sprint_id)?, sprint_name(to)?);
    issue.sprint_id = to;
    Ok(())
}

fn neighbour_rank(project: i64, id: i64) -> Result<String> {
    Issue::find(Id::from(id))?
        .filter(|i| i.project_id == project)
        .map(|i| i.rank)
        .ok_or_else(|| fail::invalid("Unknown neighbour.", "Unbekannter Nachbar."))
}

fn next_to(project: i64, rank: &str, moved: i64, above: bool) -> Result<Option<String>> {
    let text = if above {
        r#"SELECT min("rank") FROM "issue"
           WHERE "project_id" = $1 AND "rank" > $2 AND "id" <> $3"#
    } else {
        r#"SELECT max("rank") FROM "issue"
           WHERE "project_id" = $1 AND "rank" < $2 AND "id" <> $3"#
    };
    let found: Option<(Option<String>,)> = acloud::db::statement(text)
        .bind(project)
        .bind(rank.to_owned())
        .bind(moved)
        .one()?;
    Ok(found.and_then(|(rank,)| rank))
}

fn new_rank(issue: &Issue, to: &MoveTo) -> Result<Option<String>> {
    let (project, moved) = (issue.project_id, issue.id.get());
    let rank_of = |id: Option<i64>| id.map(|id| neighbour_rank(project, id)).transpose();
    let (mut low, mut high) = (rank_of(to.after_id)?, rank_of(to.before_id)?);
    match (&low, &high) {
        (Some(after), None) => high = next_to(project, after, moved, true)?,
        (None, Some(before)) => low = next_to(project, before, moved, false)?,
        (None, None) => return Ok(None),
        _ => {}
    }
    let high = high.filter(|h| low.as_ref().is_none_or(|l| l < h));
    Ok(Some(rank::between(low.as_deref(), high.as_deref())))
}

fn lock(project: i64) -> Result<()> {
    acloud::db::statement(
        r#"UPDATE "project" SET "issue_counter" = "issue_counter" WHERE "id" = $1"#,
    )
    .bind(project)
    .execute()?;
    Ok(())
}

fn in_column(issue: &Issue, column: i64) -> Result<i64> {
    let column = BoardColumn::find(Id::from(column))?.ok_or_else(fail::not_found)?;
    let home = Board::get(Id::from(column.board_id))?.project_id;
    let home = home.ok_or_else(fail::not_found)?;
    access::require(home, Level::Viewer)?;
    let held: Vec<i64> = ColumnStatus::query()
        .filter(ColumnStatus::COLUMN_ID.eq(column.id.get()))
        .all()?
        .into_iter()
        .map(|held| held.status_id)
        .collect();
    if held.contains(&issue.status_id) {
        return Ok(issue.status_id);
    }
    let there: Vec<Status> = config::statuses(home)?
        .into_iter()
        .filter(|status| held.contains(&status.id.get()))
        .collect();
    let own = config::statuses(issue.project_id)?;
    let same_name = own
        .iter()
        .find(|s| there.iter().any(|t| t.name.eq_ignore_ascii_case(&s.name)));
    same_name
        .or_else(|| {
            own.iter()
                .find(|s| there.iter().any(|t| t.category == s.category))
        })
        .map(|status| status.id.get())
        .ok_or_else(|| {
            fail::invalid(
                "The project of this issue has no status for this column.",
                "Das Projekt dieses Vorgangs hat keinen Status für diese Spalte.",
            )
        })
}

pub fn apply(loaded: &mut Loaded, to: &MoveTo) -> Result<()> {
    lock(loaded.project.id.get())?;
    let mut issue = Issue::get(loaded.issue.id)?;
    let mut changes = history::Changes::default();
    let wanted = match to.column_id {
        Some(column) => Some(in_column(&issue, column)?),
        None => to.status_id,
    };
    let entered = match wanted {
        Some(status) => set_status(&mut issue, status, &mut changes)?,
        None => None,
    };
    if let Some(sprint) = to.sprint_id {
        set_sprint(&mut issue, sprint, &mut changes)?;
    }
    if let Some(rank) = new_rank(&issue, to)? {
        issue.rank = rank;
    } else if changes.is_empty() {
        return Ok(());
    }
    if !changes.is_empty() {
        issue.updated_at = dates::now();
    }
    issue.update()?;
    let is_change = !changes.is_empty();
    let mut fields = changes.fields();
    fields.retain(|field| field == "sprint");
    changes.save(issue.id.get())?;
    if let Some(entered) = &entered {
        history::entered(issue.id.get(), &entered.status)?;
    }
    finish(&issue, &loaded.project.key, is_change, entered.is_some())?;
    rules::queue_edit(&issue, fields)?;
    loaded.issue = issue;
    after(loaded, entered)
}

fn after(loaded: &mut Loaded, entered: Option<Entered>) -> Result<()> {
    let Some(entered) = entered.filter(|entered| !entered.actions.is_empty()) else {
        return Ok(());
    };
    rules::follow(loaded.issue.id.get(), &entered.step, &entered.actions)?;
    loaded.issue = Issue::get(loaded.issue.id)?;
    Ok(())
}

fn finish(issue: &Issue, key: &str, is_change: bool, moved: bool) -> Result<()> {
    if is_change {
        let watchers = super::watch::of(issue.id.get())?;
        signals::notify(signals::Kind::Changed, issue, key, &watchers)?;
    }
    signals::issue_changed(issue, key)?;
    if moved {
        rules::queue(issue, "moved")?;
    }
    Ok(())
}

pub fn move_issue(id: i64, to: &MoveTo) -> Result<Loaded> {
    let mut loaded = load(id, Level::Member)?;
    apply(&mut loaded, to)?;
    Ok(loaded)
}
