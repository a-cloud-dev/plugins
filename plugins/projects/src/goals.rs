use std::collections::HashMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::json;

use crate::access::{self, Visible};
use crate::input::{self, nullable};
use crate::names::Names;
use crate::tables::{Goal, GoalNote, GoalWork, NewGoal, NewGoalNote, NewGoalWork};
use crate::{dates, fail, issue};

const MOST_GOALS: usize = 300;
const MOST_WORK: i64 = 50;
const MOST_NOTES: usize = 100;
const STATES: [&str; 7] = [
    "pending", "onTrack", "atRisk", "offTrack", "paused", "done", "dropped",
];
const CLOSED: [&str; 2] = ["done", "dropped"];

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct GoalView {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub state: String,
    pub owner_id: Option<String>,
    pub owner_name: Option<String>,
    pub due_date: Option<String>,
    pub done: i64,
    pub total: i64,
    pub may_edit: bool,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct WorkView {
    pub id: i64,
    pub key: String,
    pub summary: String,
    pub resolved: bool,
    pub done: i64,
    pub total: i64,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct NoteView {
    pub id: i64,
    pub user_name: Option<String>,
    pub at: i64,
    pub state: String,
    pub note: String,
}

#[acloud::data]
pub struct GoalDetail {
    pub goal: GoalView,
    pub work: Vec<WorkView>,
    pub notes: Vec<NoteView>,
}

#[acloud::data]
#[serde(tag = "op", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum GoalChange {
    Add {
        name: String,
        #[serde(default)]
        due_date: Option<String>,
        #[serde(default)]
        issue: Option<String>,
    },
    Edit {
        id: i64,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        description: Option<String>,
        #[serde(default, deserialize_with = "nullable")]
        owner_id: Option<Option<String>>,
        #[serde(default, deserialize_with = "nullable")]
        due_date: Option<Option<String>>,
    },
    Report {
        id: i64,
        state: String,
        #[serde(default)]
        note: String,
    },
    Link {
        id: i64,
        issue: String,
    },
    Unlink {
        id: i64,
        issue_id: i64,
    },
    Delete {
        id: i64,
    },
}

const WORK: &str = concat!(
    r#"SELECT w."goal_id", i."id", concat(p."key", '-', i."number"), i."summary", i."resolved_at" IS NOT NULL,
      (SELECT count(*) FROM "issue" c WHERE c."parent_id" = i."id" AND c."archived_at" IS NULL"#,
    seen!("c", "$2"),
    r#"),
      (SELECT count(*) FROM "issue" c WHERE c."parent_id" = i."id" AND c."archived_at" IS NULL AND c."resolved_at" IS NOT NULL"#,
    seen!("c", "$2"),
    r#")
    FROM "goal_work" w JOIN "issue" i ON i."id" = w."issue_id" JOIN "project" p ON p."id" = i."project_id"
    WHERE w."goal_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))
      AND i."project_id" = ANY(cast(replace(replace(cast($2 -> 'projects' AS text), '[', '{'), ']', '}') AS bigint[]))"#,
    seen!("i", "$2"),
    r#" ORDER BY w."id""#
);

type WorkRow = (i64, i64, String, String, bool, i64, i64);

fn work_of(goals: &[i64]) -> Result<HashMap<i64, Vec<WorkView>>> {
    let mut held: HashMap<i64, Vec<WorkView>> = HashMap::new();
    if goals.is_empty() {
        return Ok(held);
    }
    let found: Vec<WorkRow> = acloud::db::statement(WORK)
        .bind(Json(json!(goals)))
        .bind(Visible::load()?.sight())
        .rows()?;
    for (goal, id, key, summary, resolved, children, finished) in found {
        let (done, total) = match children {
            0 => (i64::from(resolved), 1),
            _ => (finished, children),
        };
        held.entry(goal).or_default().push(WorkView {
            id,
            key,
            summary,
            resolved,
            done,
            total,
        });
    }
    Ok(held)
}

fn may_edit(goal: &Goal) -> bool {
    let me = access::person();
    goal.created_by == me || goal.owner_id.as_ref().is_none_or(|owner| *owner == me)
}

fn view(goal: Goal, work: &[WorkView], names: &Names) -> GoalView {
    GoalView {
        may_edit: may_edit(&goal),
        id: goal.id.get(),
        owner_name: names.of(goal.owner_id.as_deref()),
        name: goal.name,
        description: goal.description,
        state: goal.state,
        owner_id: goal.owner_id,
        due_date: goal.due_date,
        done: work.iter().map(|item| item.done).sum(),
        total: work.iter().map(|item| item.total).sum(),
    }
}

pub fn list(closed: bool) -> Result<Vec<GoalView>> {
    let mut query = Goal::query();
    if !closed {
        for state in CLOSED {
            query = query.filter(Goal::STATE.ne(state.to_owned()));
        }
    }
    let mut goals = query.all()?;
    goals.sort_by_cached_key(|goal| {
        let date = goal.due_date.clone();
        (date.is_none(), date, goal.name.to_lowercase())
    });
    goals.truncate(MOST_GOALS);
    let ids: Vec<i64> = goals.iter().map(|goal| goal.id.get()).collect();
    let work = work_of(&ids)?;
    let names = Names::load(goals.iter().filter_map(|goal| goal.owner_id.clone()))?;
    let none = Vec::new();
    Ok(goals
        .into_iter()
        .map(|goal| {
            let held = work.get(&goal.id.get()).unwrap_or(&none);
            view(goal, held, &names)
        })
        .collect())
}

fn find(id: i64) -> Result<Goal> {
    Goal::find(Id::from(id))?.ok_or_else(fail::not_found)
}

pub fn detail(id: i64) -> Result<GoalDetail> {
    let goal = find(id)?;
    let work = work_of(&[id])?.remove(&id).unwrap_or_default();
    let mut notes = GoalNote::query().filter(GoalNote::GOAL_ID.eq(id)).all()?;
    notes.sort_by_key(|note| std::cmp::Reverse(note.id.get()));
    notes.truncate(MOST_NOTES);
    let people = notes.iter().map(|note| note.user_id.clone());
    let names = Names::load(people.chain(goal.owner_id.clone()))?;
    Ok(GoalDetail {
        goal: view(goal, &work, &names),
        work,
        notes: notes
            .into_iter()
            .map(|note| NoteView {
                id: note.id.get(),
                user_name: names.get(&note.user_id),
                at: note.at,
                state: note.state,
                note: note.note,
            })
            .collect(),
    })
}

fn editable(id: i64) -> Result<Goal> {
    let goal = find(id)?;
    if may_edit(&goal) {
        return Ok(goal);
    }
    Err(fail::denied(
        "Only the owner of a goal changes it.",
        "Ein Ziel ändert nur, wer dafür zuständig ist.",
    ))
}

fn date(text: Option<&str>) -> Result<Option<String>> {
    text.map(dates::checked_date).transpose()
}

fn add(name: &str, due: Option<&str>) -> Result<i64> {
    if Goal::query().count()? >= 1_000 {
        return Err(fail::invalid(
            "There are too many goals.",
            "Es gibt zu viele Ziele.",
        ));
    }
    let made = Goal::insert(NewGoal {
        name: input::name(name, 200)?,
        description: String::new(),
        state: STATES[0].to_owned(),
        owner_id: Some(access::person()),
        due_date: date(due)?,
        created_by: access::person(),
        created_at: dates::now(),
        updated_at: dates::now(),
    })?;
    Ok(made.id.get())
}

fn report(id: i64, state: &str, note: &str) -> Result<()> {
    let mut goal = editable(id)?;
    if !STATES.contains(&state) {
        return Err(fail::not_found());
    }
    let note = input::short(note, 2000)?;
    if goal.state == state && note.is_empty() {
        return Ok(());
    }
    GoalNote::insert(NewGoalNote {
        goal_id: id,
        user_id: access::person(),
        at: dates::now(),
        state: state.to_owned(),
        note,
    })?;
    goal.state = state.to_owned();
    goal.updated_at = dates::now();
    goal.update().map(drop)
}

fn link(id: i64, key: &str) -> Result<()> {
    editable(id)?;
    let issue_id = issue::by_key(key)?;
    let held = GoalWork::query().filter(GoalWork::GOAL_ID.eq(id)).all()?;
    if held.iter().any(|work| work.issue_id == issue_id) {
        return Ok(());
    }
    if held.len() as i64 >= MOST_WORK {
        return Err(fail::invalid(
            "A goal holds at most 50 issues. Link their epics instead.",
            "Ein Ziel hat höchstens 50 Vorgänge. Besser ihre Epics verknüpfen.",
        ));
    }
    GoalWork::insert(NewGoalWork {
        goal_id: id,
        issue_id,
    })
    .map(drop)
}

fn edit(goal: &mut Goal, change: GoalChange) -> Result<()> {
    let GoalChange::Edit {
        name,
        description,
        owner_id,
        due_date,
        ..
    } = change
    else {
        return Ok(());
    };
    if let Some(name) = name {
        goal.name = input::name(&name, 200)?;
    }
    if let Some(text) = description {
        goal.description = input::short(&text, 4000)?;
    }
    if let Some(due) = due_date {
        goal.due_date = date(due.as_deref())?;
    }
    if let Some(owner) = owner_id {
        if let Some(person) = &owner
            && acloud::people(std::slice::from_ref(person))?.is_empty()
        {
            return Err(fail::not_found());
        }
        goal.owner_id = owner;
    }
    goal.updated_at = dates::now();
    goal.update().map(drop)
}

pub fn change(change: GoalChange) -> Result<Option<i64>> {
    match change {
        GoalChange::Add {
            name,
            due_date,
            issue,
        } => {
            let made = add(&name, due_date.as_deref())?;
            if let Some(key) = issue {
                link(made, &key)?;
            }
            return Ok(Some(made));
        }
        GoalChange::Edit { id, .. } => edit(&mut editable(id)?, change)?,
        GoalChange::Report { id, state, note } => report(id, &state, &note)?,
        GoalChange::Link { id, issue } => link(id, &issue)?,
        GoalChange::Unlink { id, issue_id } => {
            editable(id)?;
            let held = GoalWork::query()
                .filter(GoalWork::GOAL_ID.eq(id))
                .filter(GoalWork::ISSUE_ID.eq(issue_id))
                .first()?;
            if let Some(work) = held {
                GoalWork::delete(work.id)?;
            }
        }
        GoalChange::Delete { id } => {
            let goal = editable(id)?;
            Goal::delete(goal.id)?;
        }
    }
    Ok(None)
}
