use std::io::Read;

use acloud::prelude::*;

use crate::vcard::{Address, Fields, Labeled};

type Lists = [(&'static str, fn(&Fields) -> &Vec<Labeled>, bool); 7];

const HEAD: [&str; 15] = [
    "First Name",
    "Middle Name",
    "Last Name",
    "Phonetic First Name",
    "Phonetic Last Name",
    "Name Prefix",
    "Name Suffix",
    "Nickname",
    "File As",
    "Organization Name",
    "Organization Title",
    "Organization Department",
    "Birthday",
    "Notes",
    "Labels",
];

const LISTS: Lists = [
    ("E-mail", |one| &one.emails, true),
    ("Phone", |one| &one.phones, false),
    ("Website", |one| &one.sites, false),
    ("IM", |one| &one.chats, false),
    ("Event", |one| &one.dates, false),
    ("Relation", |one| &one.relations, false),
    ("Custom Field", |one| &one.custom, false),
];

const PLACE: [&str; 7] = [
    "Label",
    "Street",
    "Extended Address",
    "City",
    "Region",
    "Postal Code",
    "Country",
];

fn written(rows: Vec<Vec<String>>) -> String {
    let mut writer = csv::WriterBuilder::new()
        .terminator(csv::Terminator::CRLF)
        .from_writer(Vec::new());
    for row in rows {
        if writer.write_record(&row).is_err() {
            break;
        }
    }
    let bytes = writer.into_inner().unwrap_or_default();
    String::from_utf8(bytes).unwrap_or_default()
}

fn width(all: &[Fields], count: impl Fn(&Fields) -> usize) -> usize {
    all.iter().map(count).max().unwrap_or_default()
}

pub fn widest<'a>(parts: impl Iterator<Item = &'a [usize]>) -> Vec<usize> {
    let mut found: Vec<usize> = Vec::new();
    for part in parts {
        found.resize(found.len().max(part.len()), 0);
        for (known, width) in found.iter_mut().zip(part) {
            *known = (*known).max(*width);
        }
    }
    found
}

fn capital(label: &str) -> String {
    let mut letters = label.chars();
    let first = letters.next().map(|c| c.to_uppercase().to_string());
    first.unwrap_or_default() + letters.as_str()
}

fn given(one: &Fields) -> String {
    let has_name = !one.given.is_empty() || !one.family.is_empty() || !one.company.is_empty();
    if has_name {
        one.given.clone()
    } else {
        one.name.clone()
    }
}

pub fn google(all: &[Fields]) -> (String, Vec<usize>) {
    let lists = LISTS.map(|(_, pick, _)| width(all, |one| pick(one).len()));
    let places = width(all, |one| one.addresses.len());
    let rows = all.iter().map(|one| google_row(one, &lists, places));
    let mut widths = lists.to_vec();
    widths.push(places);
    (written(rows.collect()), widths)
}

pub fn google_head(widths: &[usize]) -> String {
    let mut head: Vec<String> = HEAD.map(str::to_owned).to_vec();
    for ((name, ..), width) in LISTS.iter().zip(widths) {
        for number in 1..=*width {
            head.push(format!("{name} {number} - Label"));
            head.push(format!("{name} {number} - Value"));
        }
    }
    for number in 1..=widths.last().copied().unwrap_or_default() {
        head.extend(PLACE.map(|part| format!("Address {number} - {part}")));
    }
    format!("\u{feff}{}", written(vec![head]))
}

pub fn padded(
    reader: impl Read,
    from: &[usize],
    to: &[usize],
    mut write: impl FnMut(&[u8]) -> Result<()>,
) -> Result<()> {
    let mut rows = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(reader);
    let mut row = csv::StringRecord::new();
    while rows
        .read_record(&mut row)
        .map_err(|_| Error::invalid("the export is gone, start it again"))?
    {
        let mut cells = row.iter().map(str::to_owned);
        let mut line: Vec<String> = cells.by_ref().take(HEAD.len()).collect();
        for (at, (from, to)) in from.iter().zip(to).enumerate() {
            let cells_each = if at == LISTS.len() { PLACE.len() } else { 2 };
            line.extend(cells.by_ref().take(from * cells_each));
            line.extend(vec![String::new(); (to - from) * cells_each]);
        }
        write(written(vec![line]).as_bytes())?;
    }
    Ok(())
}

fn google_row(one: &Fields, widths: &[usize; 7], places: usize) -> Vec<String> {
    let mut labels = one.labels.clone();
    labels.push("* myContacts".to_owned());
    if one.starred {
        labels.push("* starred".to_owned());
    }
    let mut row = vec![
        given(one),
        one.middle.clone(),
        one.family.clone(),
        one.phonetic_given.clone(),
        one.phonetic_family.clone(),
        one.prefix.clone(),
        one.suffix.clone(),
        one.nickname.clone(),
        one.file_as.clone(),
        one.company.clone(),
        one.job.clone(),
        one.department.clone(),
        one.birthday.clone(),
        one.notes.clone(),
        labels.join(" ::: "),
    ];
    for ((_, pick, stars), width) in LISTS.iter().zip(widths) {
        for at in 0..*width {
            let entry = pick(one).get(at);
            let mark = if *stars && at == 0 { "* " } else { "" };
            row.push(entry.map_or_else(String::new, |entry| {
                format!("{mark}{}", capital(&entry.label))
            }));
            row.push(entry.map_or_else(String::new, |entry| entry.value.clone()));
        }
    }
    for at in 0..places {
        let empty = Address::default();
        let entry = one.addresses.get(at).unwrap_or(&empty);
        row.push(capital(&entry.label));
        row.extend(entry.parts().map(str::to_owned));
    }
    row
}

const OUTLOOK: [&str; 40] = [
    "First Name",
    "Middle Name",
    "Last Name",
    "Title",
    "Suffix",
    "Nickname",
    "E-mail Address",
    "E-mail 2 Address",
    "E-mail 3 Address",
    "Home Phone",
    "Home Phone 2",
    "Business Phone",
    "Business Phone 2",
    "Mobile Phone",
    "Other Phone",
    "Business Fax",
    "Company",
    "Department",
    "Job Title",
    "Business Street",
    "Business City",
    "Business State",
    "Business Postal Code",
    "Business Country/Region",
    "Home Street",
    "Home City",
    "Home State",
    "Home Postal Code",
    "Home Country/Region",
    "Other Street",
    "Other City",
    "Other State",
    "Other Postal Code",
    "Other Country/Region",
    "Birthday",
    "Anniversary",
    "Spouse",
    "Web Page",
    "Notes",
    "Categories",
];

fn numbers(one: &Fields, label: &str) -> [String; 2] {
    let known = ["home", "work", "mobile", "fax"];
    let mut found = one.phones.iter().filter(|entry| {
        entry.label == label || (label == "other" && !known.contains(&entry.label.as_str()))
    });
    [(); 2].map(|()| {
        found
            .next()
            .map(|entry| entry.value.clone())
            .unwrap_or_default()
    })
}

fn place(one: &Fields, label: &str) -> [String; 5] {
    let found = one.addresses.iter().find(|entry| {
        entry.label == label
            || (label == "other" && !["home", "work"].contains(&entry.label.as_str()))
    });
    let empty = Address::default();
    let found = found.unwrap_or(&empty);
    let street = [found.street.as_str(), found.extended.as_str()];
    let street = street.into_iter().filter(|part| !part.is_empty());
    [
        street.collect::<Vec<_>>().join(", "),
        found.city.clone(),
        found.region.clone(),
        found.code.clone(),
        found.country.clone(),
    ]
}

fn labeled(list: &[Labeled], label: &str) -> String {
    let found = list.iter().find(|entry| entry.label == label);
    found.map(|entry| entry.value.clone()).unwrap_or_default()
}

pub fn outlook_head() -> String {
    format!(
        "\u{feff}{}",
        written(vec![OUTLOOK.map(str::to_owned).to_vec()])
    )
}

pub fn outlook(all: &[Fields]) -> String {
    let mut rows = Vec::new();
    for one in all {
        let mut row = vec![
            given(one),
            one.middle.clone(),
            one.family.clone(),
            one.prefix.clone(),
            one.suffix.clone(),
            one.nickname.clone(),
        ];
        for at in 0..3 {
            row.push(
                one.emails
                    .get(at)
                    .map(|entry| entry.value.clone())
                    .unwrap_or_default(),
            );
        }
        row.extend(numbers(one, "home"));
        row.extend(numbers(one, "work"));
        for label in ["mobile", "other", "fax"] {
            let [first, _] = numbers(one, label);
            row.push(first);
        }
        row.extend([one.company.clone(), one.department.clone(), one.job.clone()]);
        for label in ["work", "home", "other"] {
            row.extend(place(one, label));
        }
        row.extend([
            one.birthday.clone(),
            labeled(&one.dates, "anniversary"),
            labeled(&one.relations, "spouse"),
            one.sites
                .first()
                .map(|entry| entry.value.clone())
                .unwrap_or_default(),
            one.notes.clone(),
            one.labels.join(";"),
        ]);
        rows.push(row);
    }
    written(rows)
}
