use super::letter::Span;
use super::model::{EventFields, EventPatch, EventView};
use super::time::{When, format_duration, format_local, local_of, parse_duration, parse_local};
use acloud::{Error, Result};

const DAY: i64 = 86_400;

fn instant(text: &str, zone: Option<&str>, is_all_day: bool) -> Option<i64> {
    let local = parse_local(text).ok()?;
    Some(When::build(local, zone, is_all_day).instant())
}

fn starts_at(view: &EventView, key: &str, patch: &EventPatch) -> Option<i64> {
    let zone = patch.time_zone.as_ref().unwrap_or(&view.fields.time_zone);
    let is_all_day = patch
        .show_without_time
        .unwrap_or(view.fields.show_without_time);
    match &patch.start {
        Some(start) => instant(start, zone.as_deref(), is_all_day),
        None => instant(
            key,
            view.fields.time_zone.as_deref(),
            view.fields.show_without_time,
        ),
    }
}

pub fn at(view: &EventView, start: i64) -> EventFields {
    let mut fields = view.fields.clone();
    let own = view
        .recurrence_overrides
        .iter()
        .find(|(key, one)| starts_at(view, key, &one.patch) == Some(start));
    let Some((_, own)) = own else {
        return fields;
    };
    let patch = own.patch.clone();
    fields.title = patch.title.unwrap_or(fields.title);
    fields.location = patch.location.unwrap_or(fields.location);
    fields.status = patch.status.unwrap_or(fields.status);
    fields.participants = patch.participants.unwrap_or(fields.participants);
    fields.show_without_time = patch.show_without_time.unwrap_or(fields.show_without_time);
    fields
}

pub fn duration(start: &str, end: &str, zone: &str) -> Result<String> {
    super::check_zone(Some(zone))?;
    let at = |text: &str| {
        let local = parse_local(text)?;
        Ok::<i64, Error>(When::build(local, Some(zone), false).instant())
    };
    let seconds = at(end)? - at(start)?;
    if seconds <= 0 {
        return Err(Error::invalid("an event ends after it starts"));
    }
    Ok(format_duration(seconds, false))
}

pub fn instant_in(start: &str, zone: &str) -> Result<i64> {
    super::check_zone(Some(zone))?;
    Ok(When::build(parse_local(start)?, Some(zone), false).instant())
}

pub fn shift(zone: Option<&str>, at: i64) -> i64 {
    local_of(zone, at).and_utc().timestamp() - at
}

pub fn span_of(fields: &EventFields, start: i64) -> Span {
    let whole_day = fields.show_without_time;
    let zone = fields.time_zone.clone().filter(|_| !whole_day);
    let seconds = parse_duration(&fields.duration).unwrap_or(0);
    let end = if whole_day {
        (start + seconds - DAY).max(start)
    } else {
        start + seconds
    };
    Span {
        from: local_of(zone.as_deref(), start),
        to: local_of(zone.as_deref(), end),
        whole_day,
        zone: zone.or_else(|| (!whole_day).then(|| "UTC".to_owned())),
    }
}

pub fn end(start: &str, duration: &str, zone: &str) -> Result<String> {
    let begin = When::build(parse_local(start)?, Some(zone), false).instant();
    let seconds = parse_duration(duration).unwrap_or(0);
    Ok(format_local(local_of(Some(zone), begin + seconds)))
}

#[cfg(test)]
mod tests {
    use super::{DAY, at};
    use crate::ical::view;

    const DATA: &str = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nBEGIN:VEVENT\r\nUID:a\r\nDTSTART;TZID=Europe/Berlin:20270302T090000\r\nDTEND;TZID=Europe/Berlin:20270302T100000\r\nRRULE:FREQ=DAILY;COUNT=3\r\nSUMMARY:Daily\r\nEND:VEVENT\r\nBEGIN:VEVENT\r\nUID:a\r\nRECURRENCE-ID;TZID=Europe/Berlin:20270303T090000\r\nDTSTART;TZID=Europe/Berlin:20270303T110000\r\nDTEND;TZID=Europe/Berlin:20270303T120000\r\nSUMMARY:Moved\r\nEND:VEVENT\r\nEND:VCALENDAR\r\n";
    const FIRST: i64 = 1_803_974_400;

    #[test]
    fn one_date_of_a_series_has_its_own_title() -> acloud::Result<()> {
        let series = view(DATA, "1")?;
        assert_eq!(at(&series, FIRST).title, "Daily");
        assert_eq!(at(&series, FIRST + DAY + 7200).title, "Moved");
        assert_eq!(at(&series, FIRST + 2 * DAY).title, "Daily");
        Ok(())
    }
}
