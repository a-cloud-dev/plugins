use std::collections::BTreeMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::Value;

use super::history::Changes;
use super::{affected, fields, patch::Patch};
use crate::tables::{Component, FixVersion, NewIssueComponent, NewIssueValue, NewIssueVersion};
use crate::tables::{CustomField, Issue, IssueComponent, IssueValue, IssueVersion};
use crate::{dates, fail};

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

pub fn fits(field: &CustomField, value: &Value) -> Result<()> {
    let text = |v: &Value| v.as_str().is_some_and(|s| s.chars().count() <= 2000);
    let fits = match field.kind.as_str() {
        "number" => value.is_number(),
        "date" => value
            .as_str()
            .is_some_and(|d| dates::parse_date(d).is_some()),
        "multiselect" => value
            .as_array()
            .is_some_and(|all| all.len() <= 50 && all.iter().all(text)),
        _ => text(value),
    };
    if fits {
        return Ok(());
    }
    Err(fail::invalid(
        "The value does not fit the field.",
        "Der Wert passt nicht zum Feld.",
    ))
}

pub fn set_values(issue: &Issue, values: &BTreeMap<String, Option<Value>>) -> Result<()> {
    for (field, value) in values {
        let id: i64 = field.parse().unwrap_or(0);
        let found = CustomField::find(Id::from(id))?
            .filter(|f| f.project_id == issue.project_id)
            .ok_or_else(|| fail::invalid("Unknown field.", "Unbekanntes Feld."))?;
        let old = IssueValue::query()
            .filter(IssueValue::ISSUE_ID.eq(issue.id.get()))
            .filter(IssueValue::FIELD_ID.eq(id))
            .first()?;
        if let Some(old) = old {
            IssueValue::delete(old.id)?;
        }
        if let Some(value) = value.as_ref().filter(|v| !v.is_null()) {
            fits(&found, value)?;
            IssueValue::insert(NewIssueValue {
                issue_id: issue.id.get(),
                field_id: id,
                value: Json(value.clone()),
            })?;
        }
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
        set_values(issue, values)?;
        changes.note("fields", None, Some(String::new()));
    }
    Ok(())
}
