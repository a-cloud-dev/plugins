use super::invalid;
use super::model::{EventPatch, RecurrenceRule};
use super::time::{parse_duration, parse_local};
use acloud::Result;

const MAX_TEXT: usize = 100_000;
const CUT: &str = " \u{2026}";
const MAX_RULES: usize = 10;
const MAX_PEOPLE: usize = 500;
const MAX_ALERTS: usize = 20;
const MAX_LINKS: usize = 50;
const ALERT_SPAN: i32 = 40_320;

pub(super) const fn is_long(text: &str) -> bool {
    text.len() > MAX_TEXT
}

pub(super) fn shorten(text: &mut String) {
    if is_long(text) {
        text.truncate(text.floor_char_boundary(MAX_TEXT));
        text.push_str(CUT);
    }
}

pub(super) fn check_text(label: &'static str, text: &str) -> Result<()> {
    if is_long(text) || text.contains('\0') {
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
    for zone in [&patch.time_zone, &patch.end_time_zone]
        .into_iter()
        .flatten()
    {
        check_zone(zone.as_deref())?;
    }
    check_people(patch)?;
    check_alerts(patch)?;
    check_links(patch)?;
    check_color(patch)
}

fn breaks_line(text: &str) -> bool {
    text.contains(['\r', '\n'])
}

fn check_people(patch: &EventPatch) -> Result<()> {
    let is_wrong = patch.participants.as_ref().is_some_and(|people| {
        people.len() > MAX_PEOPLE
            || people.values().any(|person| {
                person.email.is_empty() || breaks_line(&person.email) || breaks_line(&person.name)
            })
    });
    if is_wrong {
        return Err(invalid(
            "participants",
            "too many people or an invalid address",
        ));
    }
    Ok(())
}

fn check_alerts(patch: &EventPatch) -> Result<()> {
    let alerts = patch.alerts.as_deref().unwrap_or_default();
    if alerts.len() > MAX_ALERTS {
        return Err(invalid("alerts", "too many alerts"));
    }
    let span = -1440..=ALERT_SPAN;
    if alerts
        .iter()
        .any(|alert| !span.contains(&alert.minutes_before))
    {
        return Err(invalid("alerts", "an alert is too far from the event"));
    }
    Ok(())
}

fn check_links(patch: &EventPatch) -> Result<()> {
    let Some(links) = &patch.links else {
        return Ok(());
    };
    if links.len() > MAX_LINKS {
        return Err(invalid("links", "too many links"));
    }
    if links
        .values()
        .any(|link| breaks_line(&link.href) || breaks_line(&link.title))
    {
        return Err(invalid("links", "a link contains a line break"));
    }
    Ok(())
}

fn check_color(patch: &EventPatch) -> Result<()> {
    let color = patch.color.as_ref().and_then(|color| color.as_deref());
    if color.is_some_and(|text| text.len() > 32 || breaks_line(text)) {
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
