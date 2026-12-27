use acloud::prelude::*;

use super::fields;
use super::history::Changes;
use crate::tables::{FixVersion, Issue, IssueAffected, NewIssueAffected};

pub fn of(issue: i64) -> Result<Vec<i64>> {
    let held = IssueAffected::query()
        .filter(IssueAffected::ISSUE_ID.eq(issue))
        .all()?;
    Ok(held.into_iter().map(|row| row.version_id).collect())
}

fn put(issue: i64, versions: &[i64]) -> Result<()> {
    let held = IssueAffected::query()
        .filter(IssueAffected::ISSUE_ID.eq(issue))
        .all()?;
    for row in held {
        IssueAffected::delete(row.id)?;
    }
    IssueAffected::insert_all(versions.iter().map(|id| NewIssueAffected {
        issue_id: issue,
        version_id: *id,
    }))
    .map(drop)
}

pub fn set(issue: &Issue, ids: &[i64], changes: &mut Changes) -> Result<()> {
    let id = issue.id.get();
    let old = fields::versions(issue.project_id, &of(id)?)?;
    let new = fields::versions(issue.project_id, ids)?;
    if old == new {
        return Ok(());
    }
    let names = |held: &[(i64, String)]| {
        let names: Vec<&str> = held.iter().map(|(_, name)| name.as_str()).collect();
        Some(names.join(", "))
    };
    changes.note("affectedVersions", names(&old), names(&new));
    let ids: Vec<i64> = new.into_iter().map(|(id, _)| id).collect();
    put(id, &ids)
}

pub fn carry(issue: i64, to: i64) -> Result<()> {
    let there = FixVersion::query()
        .filter(FixVersion::PROJECT_ID.eq(to))
        .all()?;
    let mut found = Vec::new();
    for id in of(issue)? {
        let name = FixVersion::get(Id::from(id))?.name;
        let same = there.iter().find(|v| v.name.eq_ignore_ascii_case(&name));
        found.extend(same.map(|version| version.id.get()));
    }
    put(issue, &found)
}
