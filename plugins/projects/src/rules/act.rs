use acloud::prelude::*;
use acloud::serde_json::json;

use super::{Action, reach, web};
use crate::access::{self, Level};
use crate::issue::create::{self, Draft};
use crate::issue::movement::{self, MoveTo};
use crate::issue::patch::{self, Patch};
use crate::issue::{Loaded, comments, unchecked, watch};
use crate::names::Names;
use crate::project::config;
use crate::tables::{Rule, Sprint, Status};
use crate::{dates, fail, signals};

pub fn values(loaded: &Loaded) -> Result<[(&'static str, String); 6]> {
    let Loaded { issue, project } = loaded;
    let names = Names::load(issue.assignee_id.iter().chain(&issue.reporter_id).cloned())?;
    let name = |id: &Option<String>| names.of(id.as_deref()).unwrap_or_default();
    Ok([
        ("{key}", format!("{}-{}", project.key, issue.number)),
        ("{status}", Status::get(Id::from(issue.status_id))?.name),
        ("{assignee}", name(&issue.assignee_id)),
        ("{reporter}", name(&issue.reporter_id)),
        ("{due}", issue.due_date.clone().unwrap_or_default()),
        ("{summary}", issue.summary.clone()),
    ])
}

pub fn filled(loaded: &Loaded, text: &str, written: fn(&str) -> String) -> Result<String> {
    if !text.contains('{') {
        return Ok(text.to_owned());
    }
    let values = values(loaded)?;
    Ok(values.iter().fold(text.to_owned(), |text, (word, value)| {
        text.replace(word, &written(value))
    }))
}

fn labels(loaded: &Loaded, action: &Action) -> Vec<String> {
    let mut labels = loaded.issue.labels.0.clone();
    labels.retain(|label| label.to_lowercase() != action.argument.to_lowercase());
    if action.kind == "label" {
        labels.push(action.argument.clone());
    }
    labels
}

fn person(loaded: &Loaded, argument: &str) -> Option<String> {
    match argument {
        "" => None,
        "reporter" => loaded.issue.reporter_id.clone(),
        person => Some(person.to_owned()),
    }
}

fn comment(loaded: &Loaded, text: &str) -> Result<()> {
    let text = filled(loaded, text, str::to_owned)?;
    let body = json!({
        "type": "doc",
        "content": [{"type": "paragraph", "content": [{"type": "text", "text": text}]}]
    });
    comments::write(loaded, &body, None).map(drop)
}

fn notify(rule: &str, loaded: &Loaded, to: &str) -> Result<()> {
    let people = match to {
        "assignee" => loaded.issue.assignee_id.iter().cloned().collect(),
        "reporter" => loaded.issue.reporter_id.iter().cloned().collect(),
        "watchers" => watch::of(loaded.issue.id.get())?,
        person => vec![person.to_owned()],
    };
    let project = loaded.project.id.get();
    let mut kept = Vec::new();
    for person in people {
        if access::may(project, &person, Level::Viewer)? {
            kept.push(person);
        }
    }
    signals::tell(rule, &loaded.issue, &loaded.project.key, &kept)
}

fn subtask(loaded: &Loaded, summary: &str) -> Result<()> {
    let project = loaded.project.id.get();
    let types = config::types(project)?;
    let own = types.iter().find(|t| t.id.get() == loaded.issue.type_id);
    let level = own.map_or(1, |kind| kind.level) + 1;
    let below = types.iter().find(|t| t.level == level).ok_or_else(|| {
        fail::invalid(
            "This issue cannot hold others.",
            "Dieser Vorgang kann keine anderen enthalten.",
        )
    })?;
    let draft = Draft {
        type_id: below.id.get(),
        summary: filled(loaded, summary, str::to_owned)?
            .chars()
            .take(255)
            .collect(),
        parent_id: Some(loaded.issue.id.get()),
        ..Draft::default()
    };
    let draft = create::begun(&loaded.project, &draft)?;
    create::insert(&loaded.project, &draft).map(drop)
}

fn active_sprint(project: i64) -> Result<i64> {
    let found = Sprint::query()
        .filter(Sprint::PROJECT_ID.eq(project))
        .filter(Sprint::STATE.eq("active".to_owned()))
        .order_by("id")
        .first()?;
    let none = || fail::invalid("No sprint is active.", "Es läuft kein Sprint.");
    found.map(|sprint| sprint.id.get()).ok_or_else(none)
}

fn change(loaded: &mut Loaded, action: &Action) -> Result<()> {
    let mut wanted = Patch::default();
    match action.kind.as_str() {
        "assign" => wanted.assignee_id = Some(person(loaded, &action.argument)),
        "priority" => wanted.priority = action.argument.parse().ok(),
        "label" | "unlabel" => wanted.labels = Some(labels(loaded, action)),
        "flag" | "unflag" => wanted.flagged = Some(action.kind == "flag"),
        "due" => {
            let days: i64 = action.argument.parse().unwrap_or_default();
            wanted.due_date = Some(Some(dates::date_text(dates::now() + days * dates::DAY)));
        }
        _ => {}
    }
    patch::apply(loaded, &wanted)
}

pub fn on(rule: &Rule, issue: i64, action: &Action) -> Result<()> {
    let mut loaded = unchecked(issue)?;
    match action.kind.as_str() {
        "comment" => comment(&loaded, &action.argument),
        "notify" => notify(&rule.name, &loaded, &action.argument),
        "subtask" => subtask(&loaded, &action.argument),
        "web" => web::queue(rule, &loaded, action),
        "move" => {
            let meant = action.argument.parse().unwrap_or_default();
            let there = reach::status_in(loaded.project.id.get(), meant)?;
            let missing = || {
                fail::invalid(
                    "This project has no status of that name.",
                    "Dieses Projekt hat keinen Status mit diesem Namen.",
                )
            };
            let to = MoveTo {
                status_id: Some(there.ok_or_else(missing)?),
                ..MoveTo::default()
            };
            movement::apply(&mut loaded, &to)
        }
        "sprint" => {
            let to = MoveTo {
                sprint_id: Some(Some(active_sprint(loaded.project.id.get())?)),
                ..MoveTo::default()
            };
            movement::apply(&mut loaded, &to)
        }
        _ => change(&mut loaded, action),
    }
}
