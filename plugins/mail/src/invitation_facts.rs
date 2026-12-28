use std::time::Duration;

use acloud::prelude::*;

const LONGEST: usize = 500;
const LONGEST_MINUTES: u32 = 366 * 1440;
const REAL: &str = "UTC";

#[data]
#[derive(Debug, PartialEq)]
pub struct Facts {
    pub title: String,
    pub start: Timestamp,
    pub end: Timestamp,
    pub zone: String,
    pub whole_day: bool,
    pub repeats: bool,
    pub place: String,
    pub organizer: String,
    pub address: String,
    pub called_off: bool,
}

struct Line {
    name: String,
    told: Vec<(String, String)>,
    value: String,
}

impl Line {
    fn read(line: &str) -> Option<Self> {
        let mut is_quoted = false;
        let end = line.char_indices().find_map(|(at, one)| {
            is_quoted ^= one == '"';
            (one == ':' && !is_quoted).then_some(at)
        })?;
        let mut parts = line[..end].split(';');
        let name = parts.next()?.to_uppercase();
        let told = parts.filter_map(|part| part.split_once('='));
        Some(Self {
            name,
            told: told
                .map(|(key, value)| (key.to_uppercase(), value.trim_matches('"').to_owned()))
                .collect(),
            value: line[end + 1..].trim().to_owned(),
        })
    }

    fn param(&self, name: &str) -> &str {
        let found = self.told.iter().find(|(key, _)| key == name);
        found.map_or("", |(_, value)| value.as_str())
    }

    fn text(&self) -> String {
        let mut plain = String::new();
        let mut letters = self.value.chars();
        while let Some(one) = letters.next() {
            plain.push(match one {
                '\\' => match letters.next() {
                    Some('n' | 'N') | None => ' ',
                    Some(other) => other,
                },
                other => other,
            });
        }
        short(&plain)
    }

    fn moment(&self) -> Option<(Timestamp, String)> {
        let value = self.value.as_str();
        let is_real = value.ends_with('Z');
        let (day, time) = value
            .trim_end_matches('Z')
            .split_once('T')
            .unwrap_or((value, "000000"));
        let part = |text: &str, from: usize, to: usize| text.get(from..to).map(str::to_owned);
        let day = format!(
            "{}-{}-{}",
            part(day, 0, 4)?,
            part(day, 4, 6)?,
            part(day, 6, 8)?
        );
        let time = format!(
            "{}:{}:{}",
            part(time, 0, 2)?,
            part(time, 2, 4)?,
            part(time, 4, 6)?
        );
        let zone = match is_real {
            true => REAL.to_owned(),
            false => short(self.param("TZID")),
        };
        Some((format!("{day}T{time}Z").parse().ok()?, zone))
    }
}

fn lasting(text: &str) -> Option<Duration> {
    let text = text.strip_prefix('P')?;
    let (days, hours) = text.split_once('T').unwrap_or((text, ""));
    let mut minutes = 0u32;
    for (part, units) in [
        (days, &[('D', 1440)][..]),
        (hours, &[('H', 60), ('M', 1)][..]),
    ] {
        let mut rest = part;
        for (sign, worth) in units {
            if let Some((number, after)) = rest.split_once(*sign) {
                minutes = minutes.checked_add(number.parse::<u32>().ok()?.checked_mul(*worth)?)?;
                rest = after;
            }
        }
        if !rest.is_empty() {
            return None;
        }
    }
    (minutes <= LONGEST_MINUTES).then(|| Duration::from_secs(u64::from(minutes) * 60))
}

fn short(text: &str) -> String {
    text.trim().chars().take(LONGEST).collect()
}

fn lines(text: &str) -> Vec<Line> {
    let whole = text
        .replace("\r\n", "\n")
        .replace("\n ", "")
        .replace("\n\t", "");
    whole.lines().filter_map(Line::read).collect()
}

fn events(lines: Vec<Line>) -> Vec<Vec<Line>> {
    let mut found = Vec::new();
    let mut within: Vec<String> = Vec::new();
    for line in lines {
        match line.name.as_str() {
            "BEGIN" => {
                within.push(line.value.to_uppercase());
                if within == ["VCALENDAR", "VEVENT"] {
                    found.push(Vec::new());
                }
            }
            "END" => {
                within.pop();
            }
            _ if within == ["VCALENDAR", "VEVENT"] => {
                if let Some(event) = found.last_mut() {
                    event.push(line);
                }
            }
            _ => {}
        }
    }
    found
}

fn first<'a>(event: &'a [Line], name: &str) -> Option<&'a Line> {
    event.iter().find(|line| line.name == name)
}

pub fn read(text: &str) -> Option<Facts> {
    let lines = lines(text);
    let method = first(&lines, "METHOD").map_or_else(String::new, |line| line.value.to_uppercase());
    if !matches!(method.as_str(), "" | "REQUEST" | "PUBLISH" | "CANCEL") {
        return None;
    }
    let events = events(lines);
    let is_whole = |event: &&Vec<Line>| first(event, "RECURRENCE-ID").is_none();
    let event = events.iter().find(is_whole).or_else(|| events.first())?;
    let begins = first(event, "DTSTART")?;
    let (start, zone) = begins.moment()?;
    let end = first(event, "DTEND").and_then(Line::moment);
    let end = end.filter(|(end, other)| *other == zone && *end > start);
    let lasts = first(event, "DURATION").and_then(|line| lasting(&line.value));
    let host = first(event, "ORGANIZER");
    let address = host.map_or("", |host| {
        let is_mail = host
            .value
            .get(..7)
            .is_some_and(|one| one.eq_ignore_ascii_case("mailto:"));
        if is_mail { &host.value[7..] } else { "" }
    });
    let said = |name: &str| first(event, name).map_or_else(String::new, Line::text);
    Some(Facts {
        title: said("SUMMARY"),
        start,
        end: match end {
            Some((end, _)) => end,
            None => lasts.map_or(start, |lasts| start.plus(lasts)),
        },
        zone,
        whole_day: !begins.value.contains('T'),
        repeats: first(event, "RRULE").is_some(),
        place: said("LOCATION"),
        organizer: host.map_or_else(String::new, |host| short(host.param("CN"))),
        address: short(address),
        called_off: method == "CANCEL" || said("STATUS").eq_ignore_ascii_case("CANCELLED"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(method: &str, event: &str) -> String {
        let zone = "BEGIN:VTIMEZONE\nTZID:Europe/Berlin\nBEGIN:STANDARD\nDTSTART:19701025T030000\nEND:STANDARD\nEND:VTIMEZONE\n";
        format!("BEGIN:VCALENDAR\nMETHOD:{method}\n{zone}BEGIN:VEVENT\n{event}\nEND:VEVENT\nEND:VCALENDAR\n")
            .replace('\n', "\r\n")
    }

    fn at(text: &str) -> Timestamp {
        text.parse().unwrap_or_else(|_| Timestamp::now())
    }

    #[test]
    fn title_time_place_and_host_are_told() {
        let event = "DTSTART:20270102T170000Z\nDTEND:20270102T180000Z\nSUMMARY:Dinner\\, late\nLOCATION:Boathouse\\, upp\n er room\nRRULE:FREQ=WEEKLY\nORGANIZER;CN=\"Gruber: Anna\":MAILTO:anna@post.test\nBEGIN:VALARM\nSUMMARY:Wake up\nEND:VALARM";
        let facts = read(&file("REQUEST", event));
        let wanted = Facts {
            title: "Dinner, late".to_owned(),
            start: at("2027-01-02T17:00:00Z"),
            end: at("2027-01-02T18:00:00Z"),
            zone: "UTC".to_owned(),
            whole_day: false,
            repeats: true,
            place: "Boathouse, upper room".to_owned(),
            organizer: "Gruber: Anna".to_owned(),
            address: "anna@post.test".to_owned(),
            called_off: false,
        };
        assert_eq!(facts, Some(wanted));
    }

    #[test]
    fn a_time_of_another_zone_keeps_its_clock_and_names_the_zone() {
        let start = "DTSTART;TZID=\"W. Europe Standard Time\":20270102T170000";
        let one = |end: &str| read(&file("CANCEL", &format!("{start}\n{end}")));
        let same = one("DTEND;TZID=W. Europe Standard Time:20270102T183000");
        let told = same.map(|facts| (facts.start, facts.end, facts.zone, facts.called_off));
        let (start, end) = (at("2027-01-02T17:00:00Z"), at("2027-01-02T18:30:00Z"));
        assert_eq!(
            told,
            Some((start, end, "W. Europe Standard Time".to_owned(), true))
        );
        let abroad = one("DTEND;TZID=Asia/Tokyo:20270103T093000");
        assert_eq!(abroad.map(|facts| facts.end), Some(start));
    }

    #[test]
    fn a_length_gives_the_end_and_an_unknown_one_only_the_start() {
        let lasting = |length: &str| {
            let event = format!("DTSTART:20270102T170000Z\nDURATION:{length}");
            read(&file("REQUEST", &event)).map(|facts| facts.end)
        };
        for (length, end) in [
            ("PT1H30M", "2027-01-02T18:30:00Z"),
            ("P1DT2H", "2027-01-03T19:00:00Z"),
            ("P2D", "2027-01-04T17:00:00Z"),
            ("PT45M", "2027-01-02T17:45:00Z"),
        ] {
            assert_eq!(lasting(length), Some(at(end)), "{length}");
        }
        for length in [
            "P1W",
            "-PT1H",
            "PT5S",
            "PT1M2H",
            "P",
            "P1H",
            "",
            "é",
            "PT99999999999H",
        ] {
            assert_eq!(
                lasting(length),
                Some(at("2027-01-02T17:00:00Z")),
                "{length}"
            );
        }
    }

    #[test]
    fn whole_days_are_days_and_what_is_no_event_says_nothing() {
        let days = read(&file(
            "REQUEST",
            "DTSTART;VALUE=DATE:20270302\nDTEND;VALUE=DATE:20270304",
        ));
        assert_eq!(
            days.map(|facts| (facts.whole_day, facts.end)),
            Some((true, at("2027-03-04T00:00:00Z")))
        );
        for event in [
            "SUMMARY:No time",
            "DTSTART:20271399T990000Z",
            "DTSTART:äöü",
            "DTSTART:",
        ] {
            assert_eq!(read(&file("REQUEST", event)), None);
        }
        assert_eq!(read(&file("REPLY", "DTSTART:20270102T170000Z")), None);
        assert_eq!(read("BEGIN:VCALENDAR"), None);
    }
}
