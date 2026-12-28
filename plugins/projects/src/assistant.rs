use acloud::prelude::*;
use acloud::tools::Outcome;

use crate::access::{self, Visible};
use crate::exports::api::NewIssue;
use crate::issue::movement::{self, MoveTo};
use crate::issue::patch::{self, Patch};
use crate::issue::rows::{self, IssueRow};
use crate::issue::{self, by_key, comments, detail};
use crate::lookup::Lookup;
use crate::project::{directory, members, workflow};
use crate::search::run::{self, Wanted};
use crate::{fail, input, offered};

const MOST: u32 = 50;
const USUAL: u32 = 20;
const LAST_COMMENTS: usize = 10;
const TITLE_BYTES: usize = 300;
const TEXT_BYTES: usize = 6000;
const COMMENT_BYTES: usize = 1200;
const MINE: &str = "assignee = currentUser() AND resolved is empty ORDER BY due, priority DESC";

#[acloud::data]
struct Told {
    key: String,
    title: String,
    kind: String,
    status: String,
    assignee: Option<String>,
    due: Option<String>,
    done: bool,
}

#[acloud::data]
struct Said {
    by: Option<String>,
    text: String,
}

#[acloud::data]
struct Read {
    issue: Told,
    description: String,
    comments: Vec<Said>,
    next: Vec<String>,
}

fn told(rows: Vec<IssueRow>) -> Result<Vec<Told>> {
    let names = Lookup::of(&rows)?;
    Ok(rows
        .into_iter()
        .map(|row| Told {
            kind: names.kind(row.type_id),
            status: names.status(row.status_id),
            key: row.key,
            title: input::within(&row.summary, TITLE_BYTES),
            assignee: row.assignee_name,
            due: row.due_date,
            done: row.resolved,
        })
        .collect())
}

fn line(issue: &Told) -> String {
    let due = issue.due.as_ref().map(|day| format!("due {day}"));
    let parts = [Some(issue.status.clone()), issue.assignee.clone(), due];
    let known: Vec<String> = parts.into_iter().flatten().collect();
    format!("{} {} ({})", issue.key, issue.title, known.join(", "))
}

fn listed(query: &str, most: Option<u32>) -> Result<Outcome> {
    let limit = most.unwrap_or(USUAL).clamp(1, MOST) as usize;
    let wanted = Wanted {
        query,
        offset: 0,
        limit,
    };
    let (ids, total) = run::ids(&wanted, &Visible::load()?)?;
    let found = told(rows::load(&ids)?)?;
    let lines: Vec<String> = found.iter().map(line).collect();
    let head = format!("{} of {total} issues", found.len());
    Outcome::new([vec![head], lines].concat().join("\n")).data(&found)
}

pub fn mine(most: Option<u32>) -> Result<Outcome> {
    listed(MINE, most)
}

pub fn find(query: &str, most: Option<u32>) -> Result<Outcome> {
    listed(query, most)
}

pub fn read(key: &str) -> Result<Outcome> {
    let shown = detail::show(by_key(key)?)?;
    let loaded = issue::load(shown.issue.id, access::Level::Viewer)?;
    let names = crate::project::config::looks(&[shown.issue.project_id])?;
    let named = |id: i64| names.statuses.iter().find(|status| status.id == id);
    let next = workflow::next(
        loaded.issue.project_id,
        loaded.issue.type_id,
        loaded.issue.status_id,
    )?;
    let next = next.iter().filter_map(|way| named(way.to_status_id));
    let next: Vec<String> = next.map(|status| status.name.clone()).collect();
    let mut said: Vec<Said> = shown.comments.into_iter().map(said).collect();
    said.drain(..said.len().saturating_sub(LAST_COMMENTS));
    let issue = told(vec![shown.issue])?.pop().ok_or_else(fail::not_found)?;
    let read = Read {
        issue,
        description: input::within(&loaded.issue.description_text, TEXT_BYTES),
        comments: said,
        next,
    };
    let spoken = read.comments.iter().map(|comment| {
        let by = comment.by.as_deref().unwrap_or("?");
        format!("{by}: {}", comment.text)
    });
    let head = [line(&read.issue), read.description.clone()];
    let text: Vec<String> = head.into_iter().chain(spoken).collect();
    Outcome::new(text.join("\n")).data(&read)
}

fn said(comment: comments::CommentView) -> Said {
    Said {
        by: comment.author_name,
        text: input::within(&comment.body_text, COMMENT_BYTES),
    }
}

fn answered(id: i64) -> Result<Outcome> {
    let now = told(vec![rows::one(id)?])?;
    let text = now.iter().map(line).collect::<String>();
    Outcome::new(text).data(&now)
}

pub fn create(
    project: String,
    title: String,
    text: Option<String>,
    assignee: Option<String>,
    due: Option<String>,
) -> Result<Outcome> {
    let id = directory::resolve(&project)?;
    let person = assignee.map(|name| person(id, &name)).transpose()?;
    let made = offered::create(NewIssue {
        project_key: project,
        title,
        text,
    })?;
    let issue = by_key(&made.key)?;
    let rest = Patch {
        assignee_id: person.map(Some),
        due_date: due.map(Some),
        ..Patch::default()
    };
    patch::update(issue, &rest)?;
    answered(issue)
}

fn person(project: i64, name: &str) -> Result<String> {
    if name.trim().eq_ignore_ascii_case("me") {
        return Ok(access::person());
    }
    members::named(project, name.trim())?.ok_or_else(|| {
        fail::invalid(
            "Nobody of exactly that name works in this project.",
            "Niemand mit genau diesem Namen arbeitet in diesem Projekt.",
        )
    })
}

pub fn assign(key: &str, name: &str) -> Result<Outcome> {
    let id = by_key(key)?;
    let loaded = issue::load(id, access::Level::Member)?;
    let change = Patch {
        assignee_id: Some(Some(person(loaded.issue.project_id, name)?)),
        ..Patch::default()
    };
    patch::update(id, &change)?;
    answered(id)
}

pub fn comment(key: &str, text: &str) -> Result<Outcome> {
    let id = by_key(key)?;
    if text.trim().is_empty() {
        return Err(fail::invalid(
            "The comment is empty.",
            "Der Kommentar ist leer.",
        ));
    }
    comments::add(id, &offered::document(text)?, None)?;
    Ok(Outcome::new(format!("Commented on {key}.")))
}

pub fn move_to(key: &str, status: &str) -> Result<Outcome> {
    let id = by_key(key)?;
    let loaded = issue::load(id, access::Level::Member)?;
    let names = crate::project::config::looks(&[loaded.issue.project_id])?;
    let wanted = status.trim().to_lowercase();
    let mut held = names.statuses.iter();
    let to = held
        .find(|held| held.name.to_lowercase() == wanted)
        .ok_or_else(|| {
            fail::invalid(
                "This project has no status of that name.",
                "Dieses Projekt hat keinen Status mit diesem Namen.",
            )
        })?;
    let to = MoveTo {
        status_id: Some(to.id),
        ..MoveTo::default()
    };
    movement::move_issue(id, &to)?;
    answered(id)
}

#[acloud::tools]
pub mod tools {
    use acloud::prelude::*;
    use acloud::tools::Outcome;

    use crate::once;

    #[tool(
        read,
        about(
            en = "List the open issues assigned to the person, the next due first.",
            de = "Zeigt die offenen Vorgänge der Person, die nächste Frist zuerst."
        )
    )]
    fn my_open_issues(most: Option<u32>) -> Result<Outcome> {
        once::during(|| super::mine(most))
    }

    #[tool(
        read,
        about(
            en = "Find issues with a query such as: project = WEB AND status != Done AND text ~ \"ticket\" ORDER BY due.",
            de = "Findet Vorgänge mit einer Abfrage wie: project = WEB AND status != Done AND text ~ \"Fahrkarte\" ORDER BY due."
        )
    )]
    fn find_issues(query: String, most: Option<u32>) -> Result<Outcome> {
        once::during(|| super::find(&query, most))
    }

    #[tool(
        read,
        about(
            en = "Read an issue by its key, such as WEB-12: description, last comments and the statuses it can go to.",
            de = "Liest einen Vorgang nach seinem Schlüssel, etwa WEB-12: Beschreibung, letzte Kommentare und mögliche nächste Status."
        )
    )]
    fn read_issue(key: String) -> Result<Outcome> {
        once::during(|| super::read(&key))
    }

    #[tool(
        write,
        about(
            en = "Create an issue in a project, named by its key. The assignee is a full name or \"me\", the due date is written 2027-01-31.",
            de = "Legt einen Vorgang in einem Projekt an, genannt nach dessen Schlüssel. Zuständig ist ein voller Name oder \"me\", die Frist steht als 2027-01-31."
        )
    )]
    fn create_issue(
        project: String,
        title: String,
        text: Option<String>,
        assignee: Option<String>,
        due: Option<String>,
    ) -> Result<Outcome> {
        super::create(project, title, text, assignee, due)
    }

    #[tool(
        write,
        about(
            en = "Give an issue to a person, by full name or \"me\".",
            de = "Gibt einen Vorgang einer Person, nach vollem Namen oder \"me\"."
        )
    )]
    fn assign_issue(key: String, assignee: String) -> Result<Outcome> {
        super::assign(&key, &assignee)
    }

    #[tool(
        write,
        about(
            en = "Move an issue to a status of its project, such as Done.",
            de = "Setzt einen Vorgang auf einen Status seines Projekts, etwa Fertig."
        )
    )]
    fn move_issue(key: String, status: String) -> Result<Outcome> {
        super::move_to(&key, &status)
    }

    #[tool(
        write,
        about(
            en = "Write a comment on an issue.",
            de = "Schreibt einen Kommentar zu einem Vorgang."
        )
    )]
    fn comment_on_issue(key: String, text: String) -> Result<Outcome> {
        super::comment(&key, &text)
    }
}
