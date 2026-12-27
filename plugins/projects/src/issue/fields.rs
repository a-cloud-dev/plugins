use acloud::prelude::*;

use crate::access::{self, Level};
use crate::tables::{Component, FixVersion, Issue, IssueType, Sprint};
use crate::{dates, fail};

pub fn priority(value: i32) -> Result<i32> {
    if (1..=5).contains(&value) {
        return Ok(value);
    }
    Err(fail::invalid(
        "The priority is 1 to 5.",
        "Die Priorität ist 1 bis 5.",
    ))
}

pub fn points(value: f64) -> Result<f64> {
    if value.is_finite() && (0.0..=10_000.0).contains(&value) {
        return Ok(value);
    }
    Err(fail::invalid(
        "Points are between 0 and 10000.",
        "Punkte liegen zwischen 0 und 10000.",
    ))
}

pub fn minutes(value: i32) -> Result<i32> {
    if (0..=10_000_000).contains(&value) {
        return Ok(value);
    }
    Err(fail::invalid(
        "This estimate is out of range.",
        "Diese Schätzung ist außerhalb des erlaubten Bereichs.",
    ))
}

pub fn date(value: Option<&str>) -> Result<Option<String>> {
    value
        .filter(|v| !v.is_empty())
        .map(dates::checked_date)
        .transpose()
}

pub fn labels(input: &[String]) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for label in input.iter().map(|l| l.trim()).filter(|l| !l.is_empty()) {
        if label.chars().count() > 40 || label.chars().any(char::is_whitespace) {
            return Err(fail::invalid(
                "A label is one word of up to 40 characters.",
                "Ein Label ist ein Wort mit höchstens 40 Zeichen.",
            ));
        }
        if !out.iter().any(|o| o.to_lowercase() == label.to_lowercase()) {
            out.push(label.to_owned());
        }
    }
    if out.len() > 20 {
        return Err(fail::invalid(
            "An issue has at most 20 labels.",
            "Ein Vorgang hat höchstens 20 Labels.",
        ));
    }
    Ok(out)
}

pub fn kind(project: i64, id: i64) -> Result<IssueType> {
    IssueType::find(Id::from(id))?
        .filter(|t| t.project_id == project)
        .ok_or_else(|| fail::invalid("Unknown type.", "Unbekannter Typ."))
}

pub fn parent(project: i64, parent: i64, child_level: i32, child: Option<i64>) -> Result<Issue> {
    if child == Some(parent) {
        return Err(fail::invalid(
            "An issue cannot be its own parent.",
            "Ein Vorgang kann nicht sein eigener Elternvorgang sein.",
        ));
    }
    let found = Issue::find(Id::from(parent))?
        .filter(|p| p.project_id == project)
        .ok_or_else(|| fail::invalid("Unknown parent.", "Unbekannter Elternvorgang."))?;
    let level = IssueType::get(Id::from(found.type_id))?.level;
    if level + 1 != child_level {
        return Err(fail::invalid(
            "This parent cannot hold this type.",
            "Dieser Elternvorgang kann diesen Typ nicht enthalten.",
        ));
    }
    Ok(found)
}

pub fn assignee(project: i64, person: &str) -> Result<String> {
    if access::may(project, person, Level::Member)? {
        return Ok(person.to_owned());
    }
    Err(fail::invalid(
        "This person is not a member of the project.",
        "Diese Person ist kein Mitglied des Projekts.",
    ))
}

pub fn sprint(project: i64, id: i64) -> Result<Sprint> {
    Sprint::find(Id::from(id))?
        .filter(|s| s.project_id == project && s.state != "closed")
        .ok_or_else(|| {
            fail::invalid(
                "Unknown or closed sprint.",
                "Unbekannter oder abgeschlossener Sprint.",
            )
        })
}

pub fn components(project: i64, ids: &[i64]) -> Result<Vec<(i64, String)>> {
    let found = Component::query()
        .filter(Component::PROJECT_ID.eq(project))
        .order_by("name")
        .all()?;
    Ok(found
        .into_iter()
        .filter(|c| ids.contains(&c.id.get()))
        .map(|c| (c.id.get(), c.name))
        .collect())
}

pub fn keeper(project: i64, ids: &[i64]) -> Result<Option<String>> {
    if ids.is_empty() {
        return Ok(None);
    }
    let found = Component::query()
        .filter(Component::PROJECT_ID.eq(project))
        .filter(Component::ASSIGNS.eq(true))
        .order_by("name")
        .all()?;
    Ok(found
        .into_iter()
        .filter(|c| ids.contains(&c.id.get()))
        .find_map(|c| c.lead_id))
}

pub fn versions(project: i64, ids: &[i64]) -> Result<Vec<(i64, String)>> {
    let found = FixVersion::query()
        .filter(FixVersion::PROJECT_ID.eq(project))
        .order_by("name")
        .all()?;
    Ok(found
        .into_iter()
        .filter(|v| ids.contains(&v.id.get()))
        .map(|v| (v.id.get(), v.name))
        .collect())
}

pub fn summary(text: &str) -> Result<String> {
    crate::input::name(text, 255)
}
