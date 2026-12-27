use acloud::prelude::*;

use super::{Loaded, affected, catalogue, create, history, load};
use crate::access::{self, Level};
use crate::project::config;
use crate::project::directory::resolve;
use crate::secrecy;
use crate::tables::{Component, CustomField, FixVersion, FormerKey, Issue, IssueType, IssueValue};
use crate::tables::{IssueComponent, IssueVersion, NewFormerKey, NewIssueComponent};
use crate::tables::{NewIssueValue, NewIssueVersion, Project, Status};
use crate::{dates, fail, rank, signals};

#[acloud::data]
#[derive(Default, Clone)]
#[serde(rename_all = "camelCase", default)]
pub struct RelocateInput {
    pub project: String,
}

fn same_type(issue: &Issue, to: i64) -> Result<i64> {
    let old = IssueType::get(Id::from(issue.type_id))?;
    let kinds = config::type_views(&[to])?;
    kinds
        .iter()
        .find(|kind| kind.level == old.level && kind.name.eq_ignore_ascii_case(&old.name))
        .or_else(|| kinds.iter().find(|kind| kind.level == old.level))
        .map(|kind| kind.id)
        .ok_or_else(|| {
            fail::invalid(
                "The other project has no type for this issue.",
                "Das andere Projekt hat keinen Typ für diesen Vorgang.",
            )
        })
}

fn same_status(issue: &Issue, to: i64) -> Result<Status> {
    let old = Status::get(Id::from(issue.status_id))?;
    let statuses = config::statuses(to)?;
    let named = statuses
        .iter()
        .position(|s| s.category == old.category && s.name.eq_ignore_ascii_case(&old.name));
    let near = named.or_else(|| statuses.iter().position(|s| s.category == old.category));
    match near {
        Some(at) => statuses.into_iter().nth(at).ok_or_else(fail::not_found),
        None => create::start_status(to, None, None),
    }
}

fn carry_components(issue: i64, held: &[i64], to: i64) -> Result<()> {
    let there = Component::query()
        .filter(Component::PROJECT_ID.eq(to))
        .all()?;
    for row in IssueComponent::query()
        .filter(IssueComponent::ISSUE_ID.eq(issue))
        .all()?
    {
        IssueComponent::delete(row.id)?;
    }
    for &id in held {
        let name = Component::get(Id::from(id))?.name;
        if let Some(found) = there.iter().find(|c| c.name.eq_ignore_ascii_case(&name)) {
            IssueComponent::insert(NewIssueComponent {
                issue_id: issue,
                component_id: found.id.get(),
            })?;
        }
    }
    Ok(())
}

fn carry_versions(issue: i64, held: &[i64], to: i64) -> Result<()> {
    let there = FixVersion::query()
        .filter(FixVersion::PROJECT_ID.eq(to))
        .all()?;
    for row in IssueVersion::query()
        .filter(IssueVersion::ISSUE_ID.eq(issue))
        .all()?
    {
        IssueVersion::delete(row.id)?;
    }
    for &id in held {
        let name = FixVersion::get(Id::from(id))?.name;
        if let Some(found) = there.iter().find(|v| v.name.eq_ignore_ascii_case(&name)) {
            IssueVersion::insert(NewIssueVersion {
                issue_id: issue,
                version_id: found.id.get(),
            })?;
        }
    }
    Ok(())
}

fn carry_values(issue: i64, to: i64) -> Result<()> {
    let there = CustomField::query()
        .filter(CustomField::PROJECT_ID.eq(to))
        .all()?;
    let held = IssueValue::query()
        .filter(IssueValue::ISSUE_ID.eq(issue))
        .all()?;
    for value in held {
        let old = CustomField::get(Id::from(value.field_id))?;
        IssueValue::delete(value.id)?;
        let same = |f: &&CustomField| f.kind == old.kind && f.name.eq_ignore_ascii_case(&old.name);
        if let Some(found) = there.iter().find(same) {
            IssueValue::insert(NewIssueValue {
                issue_id: issue,
                field_id: found.id.get(),
                value: value.value,
            })?;
        }
    }
    Ok(())
}

fn remember_key(issue: &Issue) -> Result<()> {
    FormerKey::insert(NewFormerKey {
        project_id: issue.project_id,
        number: issue.number,
        issue_id: issue.id.get(),
    })?;
    Ok(())
}

fn one(mut issue: Issue, from: &Project, to: &Project, parent: Option<i64>) -> Result<Issue> {
    let (id, target) = (issue.id.get(), to.id.get());
    let status = same_status(&issue, target)?;
    let kind = same_type(&issue, target)?;
    issue.security_id = secrecy::same_in(&issue, target)?;
    let (components, versions) = (catalogue::components_of(id)?, catalogue::versions_of(id)?);
    remember_key(&issue)?;
    let old_key = format!("{}-{}", from.key, issue.number);
    issue.number = create::reserve_numbers(target, 1)?;
    issue.rank = rank::between(create::last_rank(target)?.as_deref(), None);
    issue.project_id = target;
    issue.type_id = kind;
    issue.status_id = status.id.get();
    issue.sprint_id = None;
    issue.parent_id = parent;
    if let Some(person) = &issue.assignee_id
        && !access::may(target, person, Level::Member)?
    {
        issue.assignee_id = None;
    }
    issue.updated_at = dates::now();
    issue.update()?;
    carry_components(id, &components, target)?;
    carry_versions(id, &versions, target)?;
    affected::carry(id, target)?;
    carry_values(id, target)?;
    let new_key = format!("{}-{}", to.key, issue.number);
    history::activity(id, "key", Some(old_key), Some(new_key))?;
    history::entered(id, &status)?;
    signals::issue_changed(&issue, &to.key)?;
    Ok(issue)
}

fn children(issue: i64) -> Result<Vec<Issue>> {
    Issue::query()
        .filter(Issue::PARENT_ID.eq(issue))
        .order_by("rank")
        .all()
}

pub fn run(id: i64, input: &RelocateInput) -> Result<Loaded> {
    let from = load(id, Level::Member)?;
    let (to, _) = access::project(resolve(&input.project)?, Level::Member)?;
    if to.id == from.project.id {
        return Ok(from);
    }
    let level = IssueType::get(Id::from(from.issue.type_id))?.level;
    if level == 0 && !children(id)?.is_empty() {
        return Err(fail::invalid(
            "Take the issues out of this epic first.",
            "Bitte zuerst die Vorgänge aus diesem Epic nehmen.",
        ));
    }
    if level == 2 {
        return Err(fail::invalid(
            "A subtask moves with its parent.",
            "Eine Unteraufgabe zieht mit ihrem Elternvorgang um.",
        ));
    }
    let subtasks = children(id)?;
    let issue = one(from.issue, &from.project, &to, None)?;
    for subtask in subtasks {
        let subtask = one(subtask, &from.project, &to, Some(id))?;
        crate::rules::queue(&subtask, "relocated")?;
    }
    crate::rules::queue(&issue, "relocated")?;
    signals::project_changed(&from.project)?;
    Ok(Loaded { issue, project: to })
}

pub fn moved(project: i64, number: i64) -> Result<Option<Issue>> {
    let former = FormerKey::query()
        .filter(FormerKey::PROJECT_ID.eq(project))
        .filter(FormerKey::NUMBER.eq(number))
        .first()?;
    match former {
        Some(former) => Issue::find(Id::from(former.issue_id)),
        None => Ok(None),
    }
}

pub fn find(project: i64, number: i64) -> Result<Option<Loaded>> {
    let former = FormerKey::query()
        .filter(FormerKey::PROJECT_ID.eq(project))
        .filter(FormerKey::NUMBER.eq(number))
        .first()?;
    let Some(former) = former else {
        return Ok(None);
    };
    let found = super::unchecked(former.issue_id)?;
    let seen = access::level(found.project.id.get())?.is_some() && secrecy::sees(&found.issue)?;
    Ok(seen.then_some(found))
}
