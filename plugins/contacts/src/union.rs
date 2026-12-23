use crate::vcard::{self, Fields, Labeled};

const MOST_PARTS: usize = 90;

fn text(all: &[Fields], pick: fn(&Fields) -> &String) -> String {
    let mut values = all.iter().map(pick).filter(|one| !one.trim().is_empty());
    values.next().cloned().unwrap_or_default()
}

fn lists(
    all: &[Fields],
    pick: fn(&Fields) -> &Vec<Labeled>,
    key: fn(&str) -> String,
) -> Vec<Labeled> {
    let mut merged: Vec<Labeled> = Vec::new();
    for entry in all.iter().flat_map(pick) {
        let same = |known: &&mut Labeled| key(&known.value) == key(&entry.value);
        match merged.iter_mut().find(same) {
            Some(known) if known.label == "other" => known.label = entry.label.clone(),
            Some(_) => {}
            None => merged.push(entry.clone()),
        }
    }
    merged.truncate(MOST_PARTS);
    merged
}

fn plain(value: &str) -> String {
    crate::text::fold(value.trim())
}

fn number(value: &str) -> String {
    let digits = crate::text::digits(value);
    match digits.len() {
        0..=6 => plain(value),
        length => digits[length - 7..].to_owned(),
    }
}

fn notes(all: &[Fields]) -> String {
    let mut kept: Vec<&str> = Vec::new();
    for note in all.iter().map(|one| one.notes.trim()) {
        if !note.is_empty() && !kept.contains(&note) {
            kept.push(note);
        }
    }
    kept.join("\n\n")
}

fn named(all: &[Fields]) -> Fields {
    let known = all
        .iter()
        .rev()
        .filter(|one| !one.given.is_empty() || !one.family.is_empty());
    let fullest = known.max_by_key(|one| {
        (
            !one.given.is_empty() && !one.family.is_empty(),
            vcard::composed(one).len(),
        )
    });
    fullest.or(all.first()).cloned().unwrap_or_default()
}

pub fn union(all: &[Fields]) -> Fields {
    let name = named(all);
    let mut labels: Vec<String> = Vec::new();
    let mut addresses: Vec<vcard::Address> = Vec::new();
    for one in all {
        for label in &one.labels {
            if !labels.contains(label) {
                labels.push(label.clone());
            }
        }
        for address in &one.addresses {
            if !addresses
                .iter()
                .any(|known| known.parts() == address.parts())
            {
                addresses.push(address.clone());
            }
        }
    }
    Fields {
        name: name.name,
        prefix: name.prefix,
        given: name.given,
        middle: name.middle,
        family: name.family,
        suffix: name.suffix,
        phonetic_given: text(all, |one| &one.phonetic_given),
        phonetic_family: text(all, |one| &one.phonetic_family),
        nickname: text(all, |one| &one.nickname),
        file_as: text(all, |one| &one.file_as),
        company: text(all, |one| &one.company),
        department: text(all, |one| &one.department),
        job: text(all, |one| &one.job),
        emails: lists(all, |one| &one.emails, plain),
        phones: lists(all, |one| &one.phones, number),
        addresses,
        sites: lists(all, |one| &one.sites, plain),
        chats: lists(all, |one| &one.chats, plain),
        birthday: text(all, |one| &one.birthday),
        dates: lists(all, |one| &one.dates, plain),
        relations: lists(all, |one| &one.relations, plain),
        custom: lists(all, |one| &one.custom, plain),
        notes: notes(all),
        labels,
        starred: all.iter().any(|one| one.starred),
    }
}

pub fn choose(fields: &mut Fields, from: &Fields, name: &str) {
    match name {
        "name" => {
            fields.name.clone_from(&from.name);
            fields.prefix.clone_from(&from.prefix);
            fields.given.clone_from(&from.given);
            fields.middle.clone_from(&from.middle);
            fields.family.clone_from(&from.family);
            fields.suffix.clone_from(&from.suffix);
        }
        "company" => fields.company.clone_from(&from.company),
        "department" => fields.department.clone_from(&from.department),
        "job" => fields.job.clone_from(&from.job),
        "nickname" => fields.nickname.clone_from(&from.nickname),
        "birthday" => fields.birthday.clone_from(&from.birthday),
        _ => {}
    }
}
