use chrono::{Datelike, NaiveDateTime, Timelike};

use crate::ical::model::ParticipationStatus;
use crate::ical::{EventFields, Letter, Method, Span, Summary};

pub struct Words {
    is_german: bool,
    pub personal: &'static str,
    invited: &'static str,
    changed: &'static str,
    cancelled: &'static str,
    accepted: &'static str,
    tentative: &'static str,
    declined: &'static str,
    repeats: &'static str,
    guests: &'static str,
    said: [&'static str; 6],
    other: &'static str,
    writes: &'static str,
    pub untitled: &'static str,
    pub birthdays: &'static str,
    turns: &'static str,
    pub open_contact: &'static str,
    days: [&'static str; 7],
    months: [&'static str; 12],
}

const ENGLISH: Words = Words {
    is_german: false,
    personal: "Personal",
    invited: "Invitation",
    changed: "Changed",
    cancelled: "Cancelled",
    accepted: "Accepted",
    tentative: "Maybe",
    declined: "Declined",
    repeats: "Repeats",
    guests: "Guests",
    said: [
        "{who} invites you to this event.",
        "{who} changed this event.",
        "{who} called this event off.",
        "{who} is coming.",
        "{who} may be coming.",
        "{who} is not coming.",
    ],
    other: "Another time is proposed",
    writes: "{who} writes to the guests of this event:",
    untitled: "(No title)",
    birthdays: "Birthdays",
    turns: "Turns",
    open_contact: "Open contact",
    days: [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ],
    months: [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ],
};

const GERMAN: Words = Words {
    is_german: true,
    personal: "Persönlich",
    invited: "Einladung",
    changed: "Geändert",
    cancelled: "Abgesagt",
    accepted: "Zugesagt",
    tentative: "Vielleicht",
    declined: "Abgelehnt",
    repeats: "Wiederholt sich",
    guests: "Gäste",
    said: [
        "{who} lädt dich zu diesem Termin ein.",
        "{who} hat diesen Termin geändert.",
        "{who} hat diesen Termin abgesagt.",
        "{who} kommt.",
        "{who} kommt vielleicht.",
        "{who} kommt nicht.",
    ],
    other: "Vorgeschlagen ist eine andere Zeit",
    writes: "{who} schreibt an die Gäste dieses Termins:",
    untitled: "(Kein Titel)",
    birthdays: "Geburtstage",
    turns: "Wird",
    open_contact: "Kontakt öffnen",
    days: [
        "Montag",
        "Dienstag",
        "Mittwoch",
        "Donnerstag",
        "Freitag",
        "Samstag",
        "Sonntag",
    ],
    months: [
        "Januar",
        "Februar",
        "März",
        "April",
        "Mai",
        "Juni",
        "Juli",
        "August",
        "September",
        "Oktober",
        "November",
        "Dezember",
    ],
};

fn clock(at: NaiveDateTime) -> String {
    format!("{}:{:02}", at.hour(), at.minute())
}

fn kind(letter: &Letter, summary: &Summary) -> usize {
    match (letter.method, summary.answer) {
        (Method::Request, _) if letter.is_new => 0,
        (Method::Request, _) => 1,
        (Method::Cancel, _) => 2,
        (Method::Reply, Some(ParticipationStatus::Accepted)) => 3,
        (Method::Reply, Some(ParticipationStatus::Declined)) => 5,
        (Method::Reply, _) => 4,
    }
}

fn named(name: &str, address: &str) -> String {
    match name.trim() {
        "" => address.to_owned(),
        name => format!("{name} ({address})"),
    }
}

impl Words {
    pub fn of(language: Option<&str>) -> &'static Self {
        if language.is_some_and(|code| code.to_ascii_lowercase().starts_with("de")) {
            &GERMAN
        } else {
            &ENGLISH
        }
    }

    pub fn birthday(&self, name: &str) -> String {
        match self.is_german {
            true => format!("Geburtstag: {name}"),
            false => format!("{name}, birthday"),
        }
    }

    pub fn age(&self, years: i64) -> String {
        format!("{} {years}", self.turns)
    }

    pub fn heading(&self, letter: &Letter, summary: &Summary) -> String {
        let words = [
            self.invited,
            self.changed,
            self.cancelled,
            self.accepted,
            self.tentative,
            self.declined,
        ];
        let word = words[kind(letter, summary)];
        let title: Vec<&str> = summary.title.split_whitespace().collect();
        format!("{word}: {}", title.join(" "))
    }

    fn day(&self, at: NaiveDateTime) -> String {
        let day = self.days[at.weekday().num_days_from_monday() as usize];
        let month = self.months[at.month0() as usize];
        let (date, year) = (at.day(), at.year());
        if self.is_german {
            format!("{day}, {date}. {month} {year}")
        } else {
            format!("{day}, {month} {date}, {year}")
        }
    }

    fn time(&self, span: &Span) -> String {
        let (from, to) = (self.day(span.from), self.day(span.to));
        let is_one_day = span.from.date() == span.to.date();
        if span.whole_day {
            return if is_one_day {
                from
            } else {
                format!("{from} – {to}")
            };
        }
        let zone = span.zone.as_ref();
        let zone = zone.map_or_else(String::new, |name| format!(" ({})", name.replace('_', " ")));
        let (start, end) = (clock(span.from), clock(span.to));
        if is_one_day {
            format!("{from}, {start} – {end}{zone}")
        } else {
            format!("{from}, {start} – {to}, {end}{zone}")
        }
    }

    pub fn message(
        &self,
        (name, address): (&str, &str),
        fields: &EventFields,
        span: &Span,
        text: &str,
    ) -> String {
        let said = self.writes.replace("{who}", &named(name, address));
        let time = self.time(span);
        let head = [&fields.title, &time, &fields.location];
        let head: Vec<&str> = head.into_iter().map(String::as_str).collect();
        format!("{said}\n\n{text}\n\n{}", head.join("\n").trim_end())
    }

    pub fn body(
        &self,
        letter: &Letter,
        summary: &Summary,
        (name, address): (&str, &str),
    ) -> String {
        let who = named(name, address);
        let said = self.said[kind(letter, summary)].replace("{who}", &who);
        let time = summary.time.as_ref().map(|span| self.time(span));
        let time = time.unwrap_or_default();
        let repeats = if summary.repeats { self.repeats } else { "" };
        let guests = match summary.guests.as_slice() {
            [] => String::new(),
            names => format!("{}: {}", self.guests, names.join(", ")),
        };
        let other = summary.proposed.as_ref();
        let other = other.map(|span| format!("{}: {}", self.other, self.time(span)));
        let other = other.unwrap_or_default();
        let head = [&summary.title, &time, repeats, &summary.place];
        let head: Vec<&str> = head.into_iter().filter(|line| !line.is_empty()).collect();
        let parts = [
            said,
            other,
            summary.note.clone(),
            head.join("\n"),
            summary.text.clone(),
            guests,
        ];
        let parts: Vec<String> = parts.into_iter().filter(|part| !part.is_empty()).collect();
        parts.join("\n\n")
    }
}

#[cfg(test)]
mod tests {
    use super::Words;
    use crate::ical::Span;
    use chrono::NaiveDateTime;

    fn span(from: &str, to: &str, whole_day: bool) -> Span {
        let at = |text| NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M").unwrap();
        Span {
            from: at(from),
            to: at(to),
            whole_day,
            zone: (!whole_day).then(|| "America/New_York".to_owned()),
        }
    }

    #[test]
    fn a_time_is_written_out_in_the_language_of_the_sender() {
        let (english, german) = (Words::of(None), Words::of(Some("de-AT")));
        let short = span("2027-03-02T09:05", "2027-03-02T10:00", false);
        assert_eq!(
            english.time(&short),
            "Tuesday, March 2, 2027, 9:05 – 10:00 (America/New York)"
        );
        assert_eq!(
            german.time(&short),
            "Dienstag, 2. März 2027, 9:05 – 10:00 (America/New York)"
        );
        let night = span("2027-03-02T23:00", "2027-03-03T01:00", false);
        assert_eq!(
            german.time(&night),
            "Dienstag, 2. März 2027, 23:00 – Mittwoch, 3. März 2027, 1:00 (America/New York)"
        );
        let whole = span("2027-03-02T00:00", "2027-03-02T00:00", true);
        assert_eq!(german.time(&whole), "Dienstag, 2. März 2027");
    }
}
