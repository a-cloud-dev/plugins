use super::names::{BORN, IGNORED, LISTS, NUMBERED, OWNERS, OWNERS_AFTER, PLACES, SINGLE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Name,
    Prefix,
    Given,
    Middle,
    Family,
    Suffix,
    PhoneticGiven,
    PhoneticFamily,
    Nickname,
    FileAs,
    Company,
    Department,
    Job,
    Birthday,
    Notes,
    Labels,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum List {
    Email,
    Phone,
    Site,
    Chat,
    Date,
    Relation,
    Custom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressPart {
    Street,
    Extended,
    City,
    Region,
    Code,
    Country,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Column {
    One(Part),
    Value(List, String),
    NumberedLabel(List, u32),
    NumberedValue(List, u32),
    Place(String, AddressPart),
    NumberedPlaceLabel(u32),
    NumberedPlace(u32, AddressPart),
    Born(usize),
    Other(String),
    Ignored,
}

fn place(name: &str) -> Option<AddressPart> {
    let found = PLACES.iter().find(|(_, names)| names.contains(&name));
    found.map(|(part, _)| *part)
}

fn numbered(name: &str) -> Option<Column> {
    let (head, part) = name.split_once(" - ")?;
    let (kind, number) = head.rsplit_once(' ')?;
    let number: u32 = number.parse().ok()?;
    let is_label = part == "label" || part == "type";
    if kind == "address" {
        return Some(match part {
            _ if is_label => Column::NumberedPlaceLabel(number),
            "formatted" => Column::Ignored,
            _ => Column::NumberedPlace(number, place(part)?),
        });
    }
    let (_, list) = NUMBERED.iter().find(|(known, _)| *known == kind)?;
    match part {
        _ if is_label => Some(Column::NumberedLabel(*list, number)),
        "value" => Some(Column::NumberedValue(*list, number)),
        _ => Some(Column::Ignored),
    }
}

fn addressed(name: &str) -> Option<Column> {
    for (word, label) in OWNERS {
        if let Some(rest) = name.strip_prefix(word) {
            return Some(Column::Place((*label).to_owned(), place(rest.trim())?));
        }
    }
    for (word, label) in OWNERS_AFTER {
        if let Some(rest) = name.strip_suffix(word) {
            return Some(Column::Place((*label).to_owned(), place(rest.trim())?));
        }
    }
    place(name).map(|part| Column::Place("other".to_owned(), part))
}

pub fn of(header: &str) -> Column {
    let name = header.trim().to_lowercase();
    if name.is_empty() || IGNORED.contains(&name.as_str()) {
        return Column::Ignored;
    }
    if let Some(at) = BORN.iter().position(|names| names.contains(&name.as_str())) {
        return Column::Born(at);
    }
    if let Some((part, _)) = SINGLE
        .iter()
        .find(|(_, names)| names.contains(&name.as_str()))
    {
        return Column::One(*part);
    }
    let list = LISTS
        .iter()
        .find(|(.., names)| names.contains(&name.as_str()));
    if let Some((list, label, _)) = list {
        return Column::Value(*list, (*label).to_owned());
    }
    numbered(&name)
        .or_else(|| addressed(&name))
        .unwrap_or_else(|| Column::Other(header.trim().to_owned()))
}
