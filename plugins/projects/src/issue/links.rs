use acloud::prelude::*;

use super::{find_by_key, history, load, unchecked};
use crate::access::{self, Level};
use crate::tables::{IssueLink, NewIssueLink};
use crate::{fail, signals};

pub const KINDS: [&str; 4] = ["blocks", "relates", "duplicates", "clones"];

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct LinkView {
    pub id: i64,
    pub kind: String,
    pub outward: bool,
    pub other: String,
    pub other_summary: String,
    pub other_resolved: bool,
}

pub fn list(issue: i64) -> Result<Vec<LinkView>> {
    let outward = IssueLink::query()
        .filter(IssueLink::FROM_ID.eq(issue))
        .all()?;
    let inward = IssueLink::query()
        .filter(IssueLink::TO_ID.eq(issue))
        .all()?;
    let mut views = Vec::new();
    let all = outward
        .into_iter()
        .map(|l| (l.to_id, true, l))
        .chain(inward.into_iter().map(|l| (l.from_id, false, l)));
    for (other, is_outward, link) in all {
        let other = unchecked(other)?;
        if access::level(other.project.id.get())?.is_none() {
            continue;
        }
        views.push(LinkView {
            id: link.id.get(),
            kind: link.kind,
            outward: is_outward,
            other: format!("{}-{}", other.project.key, other.issue.number),
            other_summary: other.issue.summary,
            other_resolved: other.issue.resolved_at.is_some(),
        });
    }
    views.sort_by_key(|v| v.id);
    Ok(views)
}

pub fn add(issue: i64, key: &str, kind: &str) -> Result<()> {
    let from = load(issue, Level::Member)?;
    if !KINDS.contains(&kind) {
        return Err(fail::invalid(
            "Unknown link type.",
            "Unbekannte Verknüpfungsart.",
        ));
    }
    let (target, _) =
        find_by_key(key)?.ok_or_else(|| fail::invalid("Unknown issue.", "Unbekannter Vorgang."))?;
    if target.id.get() == issue {
        return Err(fail::invalid(
            "An issue cannot link to itself.",
            "Ein Vorgang kann nicht mit sich selbst verknüpft werden.",
        ));
    }
    let existing = IssueLink::query()
        .filter(IssueLink::FROM_ID.eq(issue))
        .filter(IssueLink::TO_ID.eq(target.id.get()))
        .filter(IssueLink::KIND.eq(kind.to_owned()))
        .count()?;
    if existing == 0 {
        IssueLink::insert(NewIssueLink {
            from_id: issue,
            to_id: target.id.get(),
            kind: kind.to_owned(),
        })?;
        history::activity(
            issue,
            "link",
            None,
            Some(format!("{kind} {}", key.to_uppercase())),
        )?;
        signals::issue_changed(&from.issue, &from.project.key)?;
    }
    Ok(())
}

pub fn remove(id: i64) -> Result<i64> {
    let link = IssueLink::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    let from = load(link.from_id, Level::Member)?;
    IssueLink::delete(link.id)?;
    signals::issue_changed(&from.issue, &from.project.key)?;
    Ok(from.issue.id.get())
}
