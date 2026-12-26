use acloud::prelude::*;

use super::{Loaded, find_by_key, history, load};
use crate::access::{self, Level, Visible};
use crate::tables::{Issue, IssueLink, NewIssueLink, Project};
use crate::{fail, rules, signals};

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

const LINKED: &str = concat!(
    r#"SELECT l."id", l."kind", l."from_id" = $1, i."project_id",
     concat(p."key", '-', i."number"), i."summary", i."resolved_at" IS NOT NULL
   FROM "issue_link" l
   JOIN "issue" i ON i."id" = CASE WHEN l."from_id" = $1 THEN l."to_id" ELSE l."from_id" END
   JOIN "project" p ON p."id" = i."project_id"
   WHERE (l."from_id" = $1 OR l."to_id" = $1)"#,
    seen!("i", "$2"),
    r#"
   ORDER BY l."id""#
);

pub fn list(issue: i64) -> Result<Vec<LinkView>> {
    let found: Vec<(i64, String, bool, i64, String, String, bool)> = acloud::db::statement(LINKED)
        .bind(issue)
        .bind(access::sight()?)
        .rows()?;
    if found.is_empty() {
        return Ok(Vec::new());
    }
    let visible = Visible::load()?;
    Ok(found
        .into_iter()
        .filter(|link| visible.level(link.3).is_some())
        .map(
            |(id, kind, outward, _, other, other_summary, other_resolved)| LinkView {
                id,
                kind,
                outward,
                other,
                other_summary,
                other_resolved,
            },
        )
        .collect())
}

pub fn known(kind: &str) -> Result<()> {
    if KINDS.contains(&kind) {
        return Ok(());
    }
    Err(fail::invalid(
        "Unknown link type.",
        "Unbekannte Verknüpfungsart.",
    ))
}

pub fn add(issue: i64, key: &str, kind: &str) -> Result<()> {
    let from = load(issue, Level::Member)?;
    known(kind)?;
    let (target, _) =
        find_by_key(key)?.ok_or_else(|| fail::invalid("Unknown issue.", "Unbekannter Vorgang."))?;
    tie(&from, &target, kind)
}

pub fn tie(from: &Loaded, target: &Issue, kind: &str) -> Result<()> {
    let issue = from.issue.id.get();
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
    if existing > 0 {
        return Ok(());
    }
    IssueLink::insert(NewIssueLink {
        from_id: issue,
        to_id: target.id.get(),
        kind: kind.to_owned(),
    })?;
    let project = Project::get(Id::from(target.project_id))?;
    let told = format!("{kind} {}-{}", project.key, target.number);
    history::activity(issue, "link", None, Some(told))?;
    signals::issue_changed(&from.issue, &from.project.key)?;
    rules::queue(&from.issue, "linked")
}

pub fn remove(id: i64) -> Result<i64> {
    let link = IssueLink::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    let from = load(link.from_id, Level::Member)?;
    let other = Issue::get(Id::from(link.to_id))?;
    let project = Project::get(Id::from(other.project_id))?;
    IssueLink::delete(link.id)?;
    history::activity(
        link.from_id,
        "link",
        Some(format!("{} {}-{}", link.kind, project.key, other.number)),
        None,
    )?;
    signals::issue_changed(&from.issue, &from.project.key)?;
    rules::queue(&from.issue, "unlinked")?;
    Ok(from.issue.id.get())
}
