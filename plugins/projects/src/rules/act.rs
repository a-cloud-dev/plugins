use acloud::prelude::*;
use acloud::serde_json::Value;

use super::given::{Filling, read};
use super::make::{self, document};
use super::{Action, Turn, reach, web};
use crate::access::{self, Level};
use crate::issue::movement::{self, MoveTo};
use crate::issue::patch::{self, Patch};
use crate::issue::{Loaded, archive, bulk, catalogue, comments, unchecked, watch};
use crate::project::config;
use crate::{dates, fail, secrecy, signals, zone};

fn labels(loaded: &Loaded, action: &Action) -> Vec<String> {
    let mut labels = loaded.issue.labels.0.clone();
    labels.retain(|label| label.to_lowercase() != action.argument.to_lowercase());
    if action.kind == "label" {
        labels.push(action.argument.clone());
    }
    labels
}

fn with(mut held: Vec<i64>, more: i64) -> Vec<i64> {
    if !held.contains(&more) {
        held.push(more);
    }
    held
}

fn day_in(argument: &str) -> Option<Option<String>> {
    let days: i64 = argument.parse().unwrap_or_default();
    Some(Some(dates::date_text(zone::clock() + days * dates::DAY)))
}

fn active_sprint(project: i64) -> Result<i64> {
    let open = config::open_sprints(project)?;
    let none = || fail::invalid("No sprint is active.", "Es läuft kein Sprint.");
    let active = open.iter().find(|sprint| sprint.state == "active");
    active.map(|sprint| sprint.id).ok_or_else(none)
}

impl Turn<'_> {
    fn person(&self, loaded: &Loaded, argument: &str) -> Result<Option<String>> {
        Ok(match argument {
            "" => None,
            "assignee" => loaded.issue.assignee_id.clone(),
            "reporter" => loaded.issue.reporter_id.clone(),
            "initiator" if self.by.is_empty() => {
                return Err(fail::invalid(
                    "Nobody started this run.",
                    "Diesen Lauf hat niemand ausgelöst.",
                ));
            }
            "initiator" => Some(self.by.to_owned()),
            person => Some(person.to_owned()),
        })
    }

    fn points(&self, loaded: &Loaded, argument: &str) -> Result<f64> {
        let text = self.filled(loaded, argument, str::to_owned)?;
        text.trim().parse().map_err(|_| {
            fail::invalid(
                "The points are not a number.",
                "Die Punkte sind keine Zahl.",
            )
        })
    }

    fn comment(&self, loaded: &Loaded, text: &str) -> Result<()> {
        let text = self.filled(loaded, text, str::to_owned)?;
        comments::write(loaded, &document(&text), None).map(drop)
    }

    fn notify(&self, loaded: &Loaded, to: &str) -> Result<()> {
        let people = match to {
            "watchers" => watch::of(loaded.issue.id.get())?,
            to => self.person(loaded, to)?.into_iter().collect(),
        };
        let project = loaded.project.id.get();
        let mut kept = Vec::new();
        for person in people {
            if access::may(project, &person, Level::Viewer)? {
                kept.push(person);
            }
        }
        signals::tell(self.name, &loaded.issue, &loaded.project.key, &kept)
    }

    fn watch(&self, loaded: &Loaded, who: &str) -> Result<()> {
        let Some(person) = self.person(loaded, who)? else {
            return Ok(());
        };
        let sees = access::may(loaded.project.id.get(), &person, Level::Viewer)?
            && secrecy::may_see(&loaded.issue, &person)?;
        if sees {
            return watch::add(loaded.issue.id.get(), &person);
        }
        Err(fail::invalid(
            "This person cannot see the issue.",
            "Diese Person kann den Vorgang nicht sehen.",
        ))
    }

    fn sorted(&self, loaded: &Loaded, action: &Action, wanted: &mut Patch) -> Result<()> {
        let (issue, project) = (loaded.issue.id.get(), loaded.project.id.get());
        let meant = || action.argument.parse().unwrap_or_default();
        match action.kind.as_str() {
            "type" => wanted.type_id = Some(reach::kind_in(project, meant())?),
            "component" => {
                let more = reach::component_in(project, meant())?;
                wanted.component_ids = Some(with(catalogue::components_of(issue)?, more));
            }
            "version" => {
                let more = reach::version_in(project, meant())?;
                wanted.version_ids = Some(with(catalogue::versions_of(issue)?, more));
            }
            "value" => {
                let Filling { field, value } = read(&action.argument)?;
                let field = reach::field_in(project, field)?.to_string();
                let value = match value {
                    Value::String(text) => {
                        Value::from(self.filled(loaded, &text, str::to_owned)?)
                    }
                    other => other,
                };
                let value = Some(value).filter(|value| !value.is_null());
                wanted.values = Some([(field, value)].into());
            }
            _ => {}
        }
        Ok(())
    }

    fn change(&self, loaded: &mut Loaded, action: &Action) -> Result<()> {
        let mut wanted = Patch::default();
        let argument = &action.argument;
        match action.kind.as_str() {
            "assign" => wanted.assignee_id = Some(self.person(loaded, argument)?),
            "priority" => wanted.priority = argument.parse().ok(),
            "label" | "unlabel" => wanted.labels = Some(labels(loaded, action)),
            "flag" | "unflag" => wanted.flagged = Some(action.kind == "flag"),
            "due" => wanted.due_date = day_in(argument),
            "start" => wanted.start_date = day_in(argument),
            "points" => wanted.points = Some(Some(self.points(loaded, argument)?)),
            "resolution" => wanted.resolution = Some(argument.clone()),
            "summary" => wanted.summary = Some(self.title(&*loaded, argument)?),
            "describe" => {
                let text = self.filled(&*loaded, argument, str::to_owned)?;
                wanted.description = Some(Some(document(&text)));
            }
            _ => self.sorted(loaded, action, &mut wanted)?,
        }
        patch::apply(loaded, &wanted)
    }

    fn move_to(&self, loaded: &mut Loaded, action: &Action) -> Result<()> {
        let project = loaded.project.id.get();
        let to = if action.kind == "sprint" {
            MoveTo {
                sprint_id: Some(Some(active_sprint(project)?)),
                ..MoveTo::default()
            }
        } else {
            let meant = action.argument.parse().unwrap_or_default();
            let there = reach::status_in(project, meant)?;
            let missing = || {
                fail::invalid(
                    "This project has no status of that name.",
                    "Dieses Projekt hat keinen Status mit diesem Namen.",
                )
            };
            MoveTo {
                status_id: Some(there.ok_or_else(missing)?),
                ..MoveTo::default()
            }
        };
        movement::apply(loaded, &to)
    }

    pub fn act(&self, issue: i64, action: &Action) -> Result<()> {
        let mut loaded = unchecked(issue)?;
        let argument = &action.argument;
        match action.kind.as_str() {
            "comment" => self.comment(&loaded, argument),
            "notify" => self.notify(&loaded, argument),
            "watch" => self.watch(&loaded, argument),
            "subtask" => self.subtask(&loaded, argument),
            "create" => self.create(&loaded, argument),
            "log" => self.log(&loaded, argument),
            "link" => make::link(&loaded, argument),
            "clone" => make::clone(&loaded),
            "archive" => archive::mark_all(loaded, true).map(drop),
            "delete" => bulk::erase(&loaded),
            "web" => web::queue(self, &loaded, action),
            "move" | "sprint" => self.move_to(&mut loaded, action),
            _ => self.change(&mut loaded, action),
        }
    }
}
