use acloud::prelude::*;
use acloud::search::Batch;

use crate::signals;
use crate::tables::{Issue, Project};

#[acloud::search_source]
fn issues(after: Option<String>, limit: u32) -> Result<Batch> {
    let after: i64 = after.and_then(|a| a.parse().ok()).unwrap_or(0);
    let limit = limit.clamp(1, 100);
    let found = Issue::query()
        .filter(Issue::ID.gt(Id::from(after)))
        .filter(Issue::ARCHIVED_AT.is_null())
        .filter(Issue::SECURITY_ID.is_null())
        .order_by("id")
        .page(acloud::http::Page { offset: 0, limit })
        .all()?;
    let next = (found.len() == limit as usize)
        .then(|| found.last().map(|i| i.id.to_string()))
        .flatten();
    let mut entries = Vec::with_capacity(found.len());
    for issue in found {
        let project = Project::get(Id::from(issue.project_id))?;
        entries.push(signals::entry(&issue, &project.key));
    }
    Ok(Batch { entries, next })
}
