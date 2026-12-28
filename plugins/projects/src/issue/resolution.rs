use acloud::prelude::*;

use super::history::Changes;
use crate::fail;
use crate::tables::{Activity, Issue};

const USUAL: &str = "Done";
const KNOWN: [&str; 4] = [USUAL, "Won't do", "Duplicate", "Cannot reproduce"];
const LONGEST: usize = 60;

pub fn usual(done: bool) -> Option<String> {
    done.then(|| USUAL.to_owned())
}

pub fn known(name: &str) -> Option<String> {
    let found = KNOWN.iter().find(|own| own.eq_ignore_ascii_case(name));
    found.map(|own| (*own).to_owned())
}

pub fn brought(name: &str) -> Option<String> {
    let name = name.trim();
    let is_open = name.is_empty() || name.eq_ignore_ascii_case("unresolved");
    let own = || name.chars().take(LONGEST).collect();
    (!is_open).then(|| known(name).unwrap_or_else(own))
}

pub fn set(issue: &mut Issue, wanted: Option<&String>, changes: &mut Changes) -> Result<()> {
    let Some(wanted) = wanted.filter(|name| issue.resolution.as_ref() != Some(*name)) else {
        return Ok(());
    };
    if issue.resolved_at.is_none() {
        return Err(fail::invalid(
            "Only finished issues have a resolution.",
            "Nur erledigte Vorgänge haben eine Lösung.",
        ));
    }
    let new = known(wanted).ok_or_else(|| {
        fail::invalid(
            "This resolution is not known.",
            "Diese Lösung ist nicht bekannt.",
        )
    })?;
    changes.note("resolution", issue.resolution.take(), Some(new.clone()));
    issue.resolution = Some(new);
    Ok(())
}

pub struct Former {
    name: String,
    at: Option<i64>,
}

pub fn former(issue: &Issue) -> Result<Option<Former>> {
    if issue.resolved_at.is_some() {
        return Ok(None);
    }
    let of_results = || {
        Activity::query()
            .filter(Activity::ISSUE_ID.eq(issue.id.get()))
            .filter(Activity::FIELD.eq("resolution".to_owned()))
            .order_by_desc("id")
    };
    let lost = of_results().filter(Activity::NEW_VALUE.is_null()).first()?;
    let given = of_results().filter(Activity::OLD_VALUE.is_null()).first()?;
    Ok(lost.and_then(|lost| {
        Some(Former {
            name: lost.old_value?,
            at: given.map(|given| given.at),
        })
    }))
}

pub fn regain(id: i64, former: Option<Former>) -> Result<()> {
    let Some(former) = former else {
        return Ok(());
    };
    let mut issue = Issue::get(Id::from(id))?;
    if issue.resolved_at.is_none() {
        return Ok(());
    }
    let mut changes = Changes::default();
    changes.note(
        "resolution",
        issue.resolution.take(),
        Some(former.name.clone()),
    );
    issue.resolution = Some(former.name);
    issue.resolved_at = former.at.or(issue.resolved_at);
    issue.update()?;
    changes.save(id)
}
