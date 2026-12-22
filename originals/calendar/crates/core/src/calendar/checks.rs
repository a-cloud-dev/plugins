use super::model::{EventPatch, RecurrenceRule};
use super::time::{parse_duration, parse_local};
use crate::{Error, Result};

const MAX_TEXT: usize = 100_000;
const MAX_RULES: usize = 10;
const MAX_PEOPLE: usize = 500;
const MAX_ALERTS: usize = 20;
const MAX_LINKS: usize = 50;

pub(super) fn invalid(field: &'static str, reason: &str) -> Error {
    Error::invalid(field, reason)
}

pub(super) fn check_text(label: &'static str, text: &str) -> Result<()> {
    if text.len() > MAX_TEXT || text.contains('\0') {
        return Err(invalid(label, "the text is too long"));
    }
    Ok(())
}

pub(super) fn check_zone(zone: Option<&str>) -> Result<()> {
    match zone {
        Some("UTC") | None => Ok(()),
        Some(name) if super::time::zone(name).is_some() => Ok(()),
        Some(_) => Err(invalid("timeZone", "the time zone is unknown")),
    }
}

pub(super) fn check_patch(patch: &EventPatch) -> Result<()> {
    for (label, text) in [
        ("title", &patch.title),
        ("description", &patch.description),
        ("location", &patch.location),
    ] {
        check_text(label, text.as_deref().unwrap_or_default())?;
    }
    if let Some(start) = &patch.start {
        parse_local(start)?;
    }
    if let Some(duration) = &patch.duration
        && parse_duration(duration).is_none()
    {
        return Err(invalid("duration", "not an ISO 8601 duration"));
    }
    if let Some(zone) = &patch.time_zone {
        check_zone(zone.as_deref())?;
    }
    if patch.participants.as_ref().is_some_and(|people| {
        people.len() > MAX_PEOPLE
            || people.values().any(|person| {
                person.email.is_empty()
                    || person.email.contains(['\r', '\n'])
                    || person.name.contains(['\r', '\n'])
            })
    }) {
        return Err(invalid(
            "participants",
            "too many people or an invalid address",
        ));
    }
    if patch
        .alerts
        .as_ref()
        .is_some_and(|alerts| alerts.len() > MAX_ALERTS)
        || patch
            .links
            .as_ref()
            .is_some_and(|links| links.len() > MAX_LINKS)
    {
        return Err(invalid("alerts", "too many alerts or links"));
    }
    if patch.links.as_ref().is_some_and(|links| {
        links
            .values()
            .any(|link| link.href.contains(['\r', '\n']) || link.title.contains(['\r', '\n']))
    }) {
        return Err(invalid("links", "a link contains a line break"));
    }
    if patch.color.as_ref().is_some_and(|color| {
        color
            .as_deref()
            .is_some_and(|text| text.len() > 32 || text.contains(['\r', '\n']))
    }) {
        return Err(invalid("color", "the colour is invalid"));
    }
    Ok(())
}

pub(super) fn check_calendar(
    name: Option<&str>,
    color: Option<&str>,
    time_zone: Option<&str>,
) -> Result<()> {
    if name.is_some_and(|text| {
        text.trim().is_empty() || text.chars().count() > 200 || text.contains(['\r', '\n'])
    }) {
        return Err(invalid("name", "use 1 to 200 characters"));
    }
    let is_color = |text: &str| {
        text.is_empty()
            || (text.starts_with('#')
                && (4..=9).contains(&text.len())
                && text[1..].chars().all(|c| c.is_ascii_hexdigit()))
    };
    if color.is_some_and(|text| !is_color(text)) {
        return Err(invalid("color", "use a hex colour like #1a73e8"));
    }
    if time_zone.is_some_and(|zone| !zone.is_empty() && check_zone(Some(zone)).is_err()) {
        return Err(invalid("timeZone", "the time zone is unknown"));
    }
    Ok(())
}

pub(super) fn check_rules(rules: &[RecurrenceRule]) -> Result<()> {
    if rules.len() > MAX_RULES {
        return Err(invalid("recurrenceRules", "too many rules"));
    }
    Ok(())
}
