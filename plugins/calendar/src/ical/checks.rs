use super::invalid;
use super::model::{EventPatch, RecurrenceRule};
use super::time::{parse_duration, parse_local};
use acloud::Result;

const MAX_TEXT: usize = 100_000;
const MAX_RULES: usize = 10;
const MAX_PEOPLE: usize = 500;
const MAX_ALERTS: usize = 20;
const MAX_LINKS: usize = 50;
const ALERT_SPAN: i32 = 40_320;

pub(super) fn check_text(label: &'static str, text: &str) -> Result<()> {
    if text.len() > MAX_TEXT || text.contains('\0') {
        return Err(invalid(label, "the text is too long"));
    }
    Ok(())
}

pub fn check_zone(zone: Option<&str>) -> Result<()> {
    match zone {
        Some("UTC") | None => Ok(()),
        Some(name) if super::zones::zone(name).is_some() => Ok(()),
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
    check_text(
        "richDescription",
        patch
            .rich_description
            .as_ref()
            .and_then(|text| text.as_deref())
            .unwrap_or_default(),
    )?;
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
    if patch.alerts.as_ref().is_some_and(|alerts| {
        alerts
            .iter()
            .any(|alert| !(-1440..=ALERT_SPAN).contains(&alert.minutes_before))
    }) {
        return Err(invalid("alerts", "an alert is too far from the event"));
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

pub(super) fn check_rules(rules: &[RecurrenceRule]) -> Result<()> {
    if rules.len() > MAX_RULES {
        return Err(invalid("recurrenceRules", "too many rules"));
    }
    Ok(())
}
