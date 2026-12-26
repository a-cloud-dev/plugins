use std::collections::BTreeMap;

use super::columns::{self, AddressPart, Column, List, Part};
use super::decode::MARK;
use crate::dates::{self, Date};
use crate::vcard::{Address, Fields, Labeled};

const BETWEEN: &str = " ::: ";
const MOST_COLUMNS: usize = 300;

pub struct Rows {
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<String>>,
}

pub struct Layout {
    pub separator: u8,
    pub skip: usize,
}

pub fn layout(bytes: &[u8]) -> Layout {
    let mark = if bytes.starts_with(MARK) {
        MARK.len()
    } else {
        0
    };
    if let [
        b's' | b'S',
        b'e' | b'E',
        b'p' | b'P',
        b'=',
        separator,
        b'\r' | b'\n',
        ..,
    ] = bytes[mark..]
    {
        let skip = mark + 5;
        return Layout { separator, skip };
    }
    Layout {
        separator: separator(bytes),
        skip: 0,
    }
}

fn separator(bytes: &[u8]) -> u8 {
    let mut lines = bytes.split(|byte| matches!(byte, b'\n' | b'\r'));
    let first = lines.find(|line| !line.is_empty()).unwrap_or_default();
    let count = |sign: u8| first.iter().filter(|byte| **byte == sign).count();
    (*b",;\t")
        .into_iter()
        .max_by_key(|sign| (count(*sign), *sign == b','))
        .unwrap_or(b',')
}

pub fn read(text: &str, most: usize) -> Option<Rows> {
    let Layout { separator, skip } = layout(text.as_bytes());
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(separator)
        .flexible(true)
        .has_headers(false)
        .from_reader(&text.as_bytes()[skip..]);
    let mut records = reader.records().filter_map(Result::ok);
    let head = records.next()?;
    let columns: Vec<Column> = head.iter().take(MOST_COLUMNS).map(columns::of).collect();
    let is_known = |column: &&Column| !matches!(column, Column::Other(_) | Column::Ignored);
    columns.iter().find(is_known)?;
    let rows = records.take(most).map(|record| {
        record
            .iter()
            .take(MOST_COLUMNS)
            .map(str::to_owned)
            .collect()
    });
    Some(Rows {
        columns,
        rows: rows.collect(),
    })
}

#[derive(Default)]
struct Numbered {
    label: String,
    values: Vec<String>,
}

#[derive(Default)]
struct Reading {
    fields: Fields,
    lists: BTreeMap<(u8, u32), Numbered>,
    places: BTreeMap<u32, Address>,
    named_places: BTreeMap<String, Address>,
    born: [String; 3],
}

fn label(raw: &str) -> String {
    let clean = raw.trim().trim_start_matches('*').trim();
    match clean.to_lowercase().as_str() {
        "" => "other".to_owned(),
        "home" | "work" | "mobile" | "other" | "main" | "fax" | "anniversary" | "spouse"
        | "child" | "mother" | "father" | "parent" | "brother" | "sister" | "relative"
        | "friend" | "manager" | "assistant" | "partner" | "blog" | "profile" => {
            clean.to_lowercase()
        }
        "cell" => "mobile".to_owned(),
        _ => clean.to_owned(),
    }
}

fn part(address: &mut Address, part: AddressPart, value: &str) {
    let slot = match part {
        AddressPart::Street => &mut address.street,
        AddressPart::Extended => &mut address.extended,
        AddressPart::City => &mut address.city,
        AddressPart::Region => &mut address.region,
        AddressPart::Code => &mut address.code,
        AddressPart::Country => &mut address.country,
    };
    if !slot.is_empty() {
        slot.push_str(", ");
    }
    slot.push_str(&value.replace(['\r', '\n'], " "));
}

pub fn day(text: &str) -> Option<String> {
    let text = text.trim();
    if let Ok(found) = dates::normal(text) {
        return Some(found);
    }
    let sign = ['/', '.'].into_iter().find(|sign| text.contains(*sign))?;
    let mut parts = text.split(sign).map(|part| part.trim().parse::<u32>());
    let (first, second) = (parts.next()?.ok()?, parts.next()?.ok()?);
    let year = parts.next()?.ok()?;
    let (month, day) = if sign == '.' || first > 12 {
        (second, first)
    } else {
        (first, second)
    };
    let found = Date::new(i64::from(year), month, day)?;
    (year > 1000).then(|| found.to_string())
}

fn list(fields: &mut Fields, list: List) -> &mut Vec<Labeled> {
    match list {
        List::Email => &mut fields.emails,
        List::Phone => &mut fields.phones,
        List::Site => &mut fields.sites,
        List::Chat => &mut fields.chats,
        List::Date => &mut fields.dates,
        List::Relation => &mut fields.relations,
        List::Custom => &mut fields.custom,
    }
}

fn push(fields: &mut Fields, kind: List, label: &str, value: &str) {
    if kind == List::Date {
        match day(value) {
            Some(day) => fields.dates.push(Labeled::new(label, day)),
            None if value.trim_matches(['0', '/', '.']).is_empty() => {}
            None => fields.custom.push(Labeled::new(label, value)),
        }
        return;
    }
    let value = value.replace(['\r', '\n'], " ");
    list(fields, kind).push(Labeled::new(label, value));
}

fn single(fields: &mut Fields, part: Part, value: &str) {
    let slot = match part {
        Part::Name => &mut fields.name,
        Part::Prefix => &mut fields.prefix,
        Part::Given => &mut fields.given,
        Part::Middle => &mut fields.middle,
        Part::Family => &mut fields.family,
        Part::Suffix => &mut fields.suffix,
        Part::PhoneticGiven => &mut fields.phonetic_given,
        Part::PhoneticFamily => &mut fields.phonetic_family,
        Part::Nickname => &mut fields.nickname,
        Part::FileAs => &mut fields.file_as,
        Part::Company => &mut fields.company,
        Part::Department => &mut fields.department,
        Part::Job => &mut fields.job,
        Part::Notes => &mut fields.notes,
        Part::Birthday => {
            match day(value) {
                Some(day) => fields.birthday = day,
                None if value.trim_matches(['0', '/', '.']).is_empty() => {}
                None => fields.custom.push(Labeled::new("birthday", value)),
            }
            return;
        }
        Part::Labels => {
            for name in value.split([',', ';']).flat_map(|one| one.split(BETWEEN)) {
                let name = name.trim();
                if name.eq_ignore_ascii_case("* starred") {
                    fields.starred = true;
                } else if !name.is_empty() && !name.starts_with('*') {
                    fields.labels.push(name.to_owned());
                }
            }
            return;
        }
    };
    if slot.is_empty() {
        value.clone_into(slot);
    }
}

fn take(reading: &mut Reading, column: &Column, value: &str) {
    match column {
        Column::One(part) => single(&mut reading.fields, *part, value),
        Column::Value(list, label) => push(&mut reading.fields, *list, label, value),
        Column::NumberedLabel(list, number) => {
            let slot = reading.lists.entry((*list as u8, *number)).or_default();
            slot.label = label(value);
            if value.trim_start().starts_with('*') && *list == List::Email {
                slot.values.reverse();
            }
        }
        Column::NumberedValue(list, number) => {
            let slot = reading.lists.entry((*list as u8, *number)).or_default();
            slot.values = value.split(BETWEEN).map(str::to_owned).collect();
        }
        Column::Place(name, which) => {
            let slot = reading.named_places.entry(name.clone()).or_default();
            slot.label.clone_from(name);
            part(slot, *which, value);
        }
        Column::NumberedPlaceLabel(number) => {
            reading.places.entry(*number).or_default().label = label(value);
        }
        Column::NumberedPlace(number, which) => {
            part(reading.places.entry(*number).or_default(), *which, value);
        }
        Column::Born(at) => value.clone_into(&mut reading.born[*at]),
        Column::Other(name) => push(&mut reading.fields, List::Custom, name, value),
        Column::Ignored => {}
    }
}

const LISTS: [List; 7] = [
    List::Email,
    List::Phone,
    List::Site,
    List::Chat,
    List::Date,
    List::Relation,
    List::Custom,
];

fn birthday([year, month, day]: &[String; 3]) -> Option<String> {
    let number = |text: &str| text.parse::<u32>().ok();
    let (month, day) = (number(month)?, number(day)?);
    let year = match number(year) {
        Some(year) => format!("{year:04}"),
        None => "-".to_owned(),
    };
    dates::normal(&format!("{year}-{month:02}-{day:02}")).ok()
}

fn unwrapped(value: &str) -> &str {
    let inner = value.strip_prefix("=\"");
    inner
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(value)
        .trim()
}

pub fn person(columns: &[Column], row: &[String]) -> Fields {
    let mut reading = Reading::default();
    for (column, value) in columns.iter().zip(row) {
        let value = unwrapped(value.trim());
        if !value.is_empty() {
            take(&mut reading, column, value);
        }
    }
    let Reading {
        mut fields,
        lists,
        places,
        named_places,
        born,
    } = reading;
    if fields.birthday.is_empty() {
        fields.birthday = birthday(&born).unwrap_or_default();
    }
    for ((kind, _), found) in lists {
        let kind = LISTS.into_iter().find(|list| *list as u8 == kind);
        let label = match found.label.as_str() {
            "" => "other",
            label => label,
        };
        for value in found.values.iter().filter(|one| !one.trim().is_empty()) {
            if let Some(kind) = kind {
                push(&mut fields, kind, label, value.trim());
            }
        }
    }
    for mut address in places.into_values().chain(named_places.into_values()) {
        if address.label.is_empty() {
            "other".clone_into(&mut address.label);
        }
        if address.parts().iter().any(|part| !part.is_empty()) {
            fields.addresses.push(address);
        }
    }
    fields.tidy()
}
