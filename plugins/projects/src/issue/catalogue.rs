use acloud::prelude::*;

use super::history::Changes;
use super::{affected, fields, own_values, patch::Patch};
use crate::tables::{Component, FixVersion, NewIssueComponent, NewIssueVersion};
use crate::tables::{Issue, IssueComponent, IssueVersion};

fn join(names: &[(i64, String)]) -> Option<String> {
    let names: Vec<&str> = names.iter().map(|(_, name)| name.as_str()).collect();
    Some(names.join(", "))
}

pub fn components_of(issue: i64) -> Result<Vec<i64>> {
    Ok(IssueComponent::query()
        .filter(IssueComponent::ISSUE_ID.eq(issue))
        .all()?
        .into_iter()
        .map(|c| c.component_id)
        .collect())
}

pub fn versions_of(issue: i64) -> Result<Vec<i64>> {
    Ok(IssueVersion::query()
        .filter(IssueVersion::ISSUE_ID.eq(issue))
        .all()?
        .into_iter()
        .map(|v| v.version_id)
        .collect())
}

fn names_of<T: Table>(
    ids: &[i64],
    name: fn(i64) -> Result<Option<T>>,
    of: fn(T) -> String,
) -> Result<Vec<(i64, String)>> {
    let mut found = Vec::new();
    for &id in ids {
        if let Some(row) = name(id)? {
            found.push((id, of(row)));
        }
    }
    Ok(found)
}

fn set_components(issue: &Issue, ids: &[i64], changes: &mut Changes) -> Result<()> {
    let old = names_of(
        &components_of(issue.id.get())?,
        |id| Component::find(Id::from(id)),
        |c| c.name,
    )?;
    let new = fields::components(issue.project_id, ids)?;
    changes.note("components", join(&old), join(&new));
    for row in IssueComponent::query()
        .filter(IssueComponent::ISSUE_ID.eq(issue.id.get()))
        .all()?
    {
        IssueComponent::delete(row.id)?;
    }
    for (id, _) in new {
        IssueComponent::insert(NewIssueComponent {
            issue_id: issue.id.get(),
            component_id: id,
        })?;
    }
    Ok(())
}

fn set_versions(issue: &Issue, ids: &[i64], changes: &mut Changes) -> Result<()> {
    let old = names_of(
        &versions_of(issue.id.get())?,
        |id| FixVersion::find(Id::from(id)),
        |v| v.name,
    )?;
    let new = fields::versions(issue.project_id, ids)?;
    changes.note("fixVersions", join(&old), join(&new));
    for row in IssueVersion::query()
        .filter(IssueVersion::ISSUE_ID.eq(issue.id.get()))
        .all()?
    {
        IssueVersion::delete(row.id)?;
    }
    for (id, _) in new {
        IssueVersion::insert(NewIssueVersion {
            issue_id: issue.id.get(),
            version_id: id,
        })?;
    }
    Ok(())
}

pub fn apply(issue: &Issue, patch: &Patch, changes: &mut Changes) -> Result<()> {
    if let Some(ids) = &patch.component_ids {
        set_components(issue, ids, changes)?;
    }
    if let Some(ids) = &patch.version_ids {
        set_versions(issue, ids, changes)?;
    }
    if let Some(ids) = &patch.affected_ids {
        affected::set(issue, ids, changes)?;
    }
    if let Some(values) = &patch.values {
        own_values::set(issue, values, changes)?;
    }
    Ok(())
}
