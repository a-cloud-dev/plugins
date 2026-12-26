use acloud::prelude::*;

use super::history::Changes;
use crate::fail;
use crate::tables::Issue;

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
