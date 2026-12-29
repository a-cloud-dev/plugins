use acloud::http::Json;
use acloud::prelude::*;

use super::{boards, config, templates};
use crate::fail::Tongue;
use crate::issue::create;
use crate::tables::{Activity, NewActivity};
use crate::tables::{Issue, IssueType, NewIssue, NewSprint, NewStatusLog, Project, Sprint, Status};
use crate::tables::{IssueLink, NewIssueLink, StatusLog};
use crate::{access, dates, fail, rank};

const SPRINT_DAYS: i64 = 14;

#[derive(Clone, Copy, PartialEq)]
enum When {
    Backlog,
    Next,
    Now,
    Past,
}

struct Example {
    kind: &'static str,
    text: (&'static str, &'static str),
    parent: Option<usize>,
    when: When,
    points: Option<f64>,
    priority: i32,
    began: Option<i64>,
    done: Option<i64>,
}

const fn example(
    kind: &'static str,
    text: (&'static str, &'static str),
    parent: Option<usize>,
    when: When,
) -> Example {
    Example {
        kind,
        text,
        parent,
        when,
        points: None,
        priority: 3,
        began: None,
        done: None,
    }
}

impl Example {
    fn made(&self) -> i64 {
        match (self.kind, self.when) {
            ("Epic", _) => 21,
            (_, When::Past) => 20,
            (_, When::Now) => 8,
            (_, When::Next) => 4,
            (_, When::Backlog) => 2,
        }
    }

    const fn sized(mut self, points: f64, priority: i32) -> Self {
        self.points = Some(points);
        self.priority = priority;
        self
    }

    const fn worked(mut self, began: i64, done: Option<i64>) -> Self {
        self.began = Some(began);
        self.done = done;
        self
    }
}

const EXAMPLES: [Example; 14] = [
    example(
        "Epic",
        ("Guests book online", "Gäste buchen online"),
        None,
        When::Backlog,
    ),
    example(
        "Epic",
        ("Tickets on the phone", "Fahrkarten auf dem Handy"),
        None,
        When::Backlog,
    ),
    example(
        "Story",
        ("Choose a ferry and a time", "Fähre und Uhrzeit wählen"),
        Some(0),
        When::Past,
    )
    .sized(5.0, 4)
    .worked(17, Some(11)),
    example(
        "Task",
        ("Write down the fares", "Fahrpreise zusammentragen"),
        Some(0),
        When::Past,
    )
    .sized(2.0, 3)
    .worked(15, Some(13)),
    example(
        "Bug",
        (
            "The calendar starts on the wrong day",
            "Der Kalender beginnt am falschen Tag",
        ),
        Some(0),
        When::Past,
    )
    .sized(3.0, 5)
    .worked(12, Some(9)),
    example(
        "Story",
        ("Pay by card", "Mit Karte bezahlen"),
        Some(0),
        When::Now,
    )
    .sized(8.0, 5)
    .worked(3, None),
    example(
        "Story",
        ("Send a confirmation", "Bestätigung verschicken"),
        Some(0),
        When::Now,
    )
    .sized(3.0, 3)
    .worked(4, Some(1)),
    example(
        "Task",
        ("Test with three guests", "Mit drei Gästen ausprobieren"),
        Some(0),
        When::Now,
    )
    .sized(2.0, 3),
    example(
        "Subtask",
        (
            "Ask the harbour office for a desk",
            "Hafenbüro nach einem Tisch fragen",
        ),
        Some(7),
        When::Now,
    ),
    example(
        "Story",
        ("Show the ticket as a code", "Fahrkarte als Code zeigen"),
        Some(1),
        When::Next,
    )
    .sized(5.0, 4),
    example(
        "Story",
        (
            "Keep tickets without a network",
            "Fahrkarten ohne Netz behalten",
        ),
        Some(1),
        When::Next,
    )
    .sized(8.0, 3),
    example(
        "Task",
        ("Draw the ticket", "Fahrkarte gestalten"),
        Some(1),
        When::Backlog,
    )
    .sized(3.0, 2),
    example(
        "Bug",
        (
            "Long names run out of the box",
            "Lange Namen laufen aus dem Feld",
        ),
        None,
        When::Backlog,
    )
    .sized(1.0, 2),
    example(
        "Task",
        ("Plan the opening day", "Eröffnungstag planen"),
        None,
        When::Backlog,
    ),
];

struct Sprints {
    past: i64,
    now: i64,
    next: i64,
}

fn sprint(project: &Project, number: i64, state: &str, starts: Option<i64>) -> Result<i64> {
    let length = SPRINT_DAYS * dates::DAY;
    let is_past = state == "closed";
    let made = Sprint::insert(NewSprint {
        project_id: project.id.get(),
        board_id: boards::main(project.id.get())?.id.get(),
        name: format!("{} Sprint {number}", project.key),
        goal: String::new(),
        state: state.to_owned(),
        starts_at: starts,
        ends_at: starts.map(|at| at + length),
        completed_at: starts.filter(|_| is_past).map(|at| at + length),
        committed_points: starts.map(|_| if is_past { 10.0 } else { 13.0 }),
        completed_points: is_past.then_some(10.0),
        capacity: Some(15.0),
        created_at: starts.unwrap_or_else(dates::now) - dates::DAY,
    })?;
    Ok(made.id.get())
}

fn sprints(project: &Project) -> Result<Option<Sprints>> {
    if project.kind != "scrum" {
        return Ok(None);
    }
    let now = dates::now();
    Ok(Some(Sprints {
        past: sprint(project, 1, "closed", Some(now - 19 * dates::DAY))?,
        now: sprint(project, 2, "active", Some(now - 5 * dates::DAY))?,
        next: sprint(project, 3, "planned", None)?,
    }))
}

struct Seed<'a> {
    tongue: Tongue,
    project: &'a Project,
    types: Vec<IssueType>,
    statuses: Vec<Status>,
    sprints: Option<Sprints>,
}

const STEP: i64 = 17 * 60;

struct Event {
    issue: i64,
    at: i64,
    field: &'static str,
    from: Option<String>,
    to: Option<String>,
}

fn tell(mut events: Vec<Event>) -> Result<()> {
    events.sort_by_key(|event| event.at);
    for event in events {
        Activity::insert(NewActivity {
            issue_id: event.issue,
            actor_id: access::person(),
            at: event.at,
            field: event.field.to_owned(),
            old_value: event.from,
            new_value: event.to,
        })?;
    }
    Ok(())
}

impl Seed<'_> {
    fn status(&self, category: &str) -> Result<&Status> {
        self.statuses
            .iter()
            .find(|status| status.category == category)
            .ok_or_else(fail::not_found)
    }

    fn sprint(&self, when: When) -> Option<i64> {
        let sprints = self.sprints.as_ref()?;
        match when {
            When::Backlog => None,
            When::Next => Some(sprints.next),
            When::Now => Some(sprints.now),
            When::Past => Some(sprints.past),
        }
    }

    fn insert(
        &self,
        item: &Example,
        parent: Option<i64>,
        last: Option<&str>,
        ago: &dyn Fn(i64) -> i64,
    ) -> Result<Issue> {
        let category = match (item.began, item.done) {
            (_, Some(_)) => "done",
            (Some(_), None) => "progress",
            _ => "todo",
        };
        let name = self.tongue.say(templates::type_words(item.kind));
        let kind = self.types.iter().find(|kind| kind.name == name);
        let me = access::person();
        Issue::insert(NewIssue {
            project_id: self.project.id.get(),
            number: create::reserve_numbers(self.project.id.get(), 1)?,
            type_id: kind.ok_or_else(fail::not_found)?.id.get(),
            summary: self.tongue.say(item.text),
            description: None,
            description_text: String::new(),
            status_id: self.status(category)?.id.get(),
            resolution: item.done.map(|_| "Done".to_owned()),
            priority: item.priority,
            assignee_id: item.began.map(|_| me.clone()),
            reporter_id: Some(me),
            start_date: (item.kind == "Epic").then(|| dates::date_text(ago(19))),
            due_date: (item.kind == "Epic").then(|| dates::date_text(ago(-40))),
            points: item.points,
            original_estimate: None,
            remaining_estimate: None,
            parent_id: parent,
            sprint_id: self.sprint(item.when),
            rank: rank::between(last, None),
            labels: Json(vec![self.tongue.say(("example", "beispiel"))]),
            created_at: ago(item.made()),
            updated_at: ago(item.done.or(item.began).unwrap_or(item.made())),
            resolved_at: item.done.map(ago),
            flagged_at: None,
            archived_at: None,
            security_id: None,
            team_id: None,
            old_key: None,
        })
    }

    fn log(
        &self,
        issue: i64,
        item: &Example,
        ago: &dyn Fn(i64) -> i64,
        events: &mut Vec<Event>,
    ) -> Result<()> {
        let mut event = |at, field, from, to| {
            events.push(Event {
                issue,
                at,
                field,
                from,
                to,
            })
        };
        let mut before: Option<String> = None;
        let steps = [
            ("todo", Some(item.made())),
            ("progress", item.began),
            ("done", item.done),
        ];
        for (category, days) in steps {
            let Some(days) = days else { continue };
            let status = self.status(category)?;
            StatusLog::insert(NewStatusLog {
                issue_id: issue,
                status_id: status.id.get(),
                category: category.to_owned(),
                at: ago(days),
            })?;
            let name = Some(status.name.clone());
            match before.replace(status.name.clone()) {
                None => event(ago(days), "created", None, None),
                from => event(ago(days), "status", from, name),
            }
            if category == "done" {
                event(ago(days), "resolution", None, Some("Done".to_owned()));
            }
        }
        Ok(())
    }
}

pub fn fill(project: &Project, tongue: Tongue) -> Result<()> {
    let id = project.id.get();
    let seed = Seed {
        tongue,
        project,
        types: config::types(id)?,
        statuses: config::statuses(id)?,
        sprints: sprints(project)?,
    };
    let now = dates::now();
    let mut made: Vec<Issue> = Vec::new();
    let mut events: Vec<Event> = Vec::new();
    for (item, step) in EXAMPLES.iter().zip(0..) {
        let ago = |days: i64| now - days * dates::DAY + step * STEP;
        let parent = item.parent.and_then(|at| made.get(at)).map(|p| p.id.get());
        let last = made.last().map(|issue| issue.rank.clone());
        let issue = seed.insert(item, parent, last.as_deref(), &ago)?;
        seed.log(issue.id.get(), item, &ago, &mut events)?;
        made.push(issue);
    }
    tell(events)?;
    if let (Some(from), Some(to)) = (made.get(5), made.get(6)) {
        IssueLink::insert(NewIssueLink {
            from_id: from.id.get(),
            to_id: to.id.get(),
            kind: "blocks".to_owned(),
        })?;
    }
    Ok(())
}
