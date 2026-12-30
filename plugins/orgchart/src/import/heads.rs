use acloud::prelude::*;

use super::read::Cells;
use crate::language::refuse;
use crate::text;

const WORDS: &[(Field, &[&str])] = &[
    (
        Field::Roles,
        &["roles", "duties", "rollen", "funktionen", "aufgaben"],
    ),
    (
        Field::Name,
        &[
            "name",
            "full name",
            "display name",
            "employee",
            "person",
            "vollständiger name",
            "anzeigename",
            "mitarbeiter",
            "mitarbeitende",
            "mitarbeiterin",
        ],
    ),
    (
        Field::First,
        &["first name", "given name", "firstname", "vorname"],
    ),
    (
        Field::Last,
        &[
            "last name",
            "surname",
            "family name",
            "lastname",
            "nachname",
            "familienname",
        ],
    ),
    (
        Field::Address,
        &[
            "email",
            "e mail",
            "mail",
            "email address",
            "e mail address",
            "work email",
            "address",
            "adresse",
            "e mail adresse",
            "email adresse",
            "mailadresse",
        ],
    ),
    (
        Field::Title,
        &[
            "title",
            "job title",
            "position",
            "role",
            "job",
            "titel",
            "funktion",
            "rolle",
            "stelle",
            "berufsbezeichnung",
            "stellenbezeichnung",
        ],
    ),
    (
        Field::Department,
        &[
            "department",
            "team",
            "division",
            "unit",
            "abteilung",
            "bereich",
            "abteilung team",
        ],
    ),
    (
        Field::Place,
        &[
            "place", "location", "office", "city", "site", "ort", "standort", "büro", "stadt",
        ],
    ),
    (
        Field::Phone,
        &[
            "phone",
            "telephone",
            "phone number",
            "work phone",
            "mobile",
            "telefon",
            "telefonnummer",
            "handy",
            "mobil",
            "rufnummer",
        ],
    ),
    (
        Field::Lead,
        &[
            "lead",
            "manager",
            "supervisor",
            "reports to",
            "boss",
            "manager email",
            "supervisor email",
            "manager name",
            "manager id",
            "leitung",
            "vorgesetzter",
            "vorgesetzte",
            "vorgesetzte r",
            "führungskraft",
            "berichtet an",
            "leitung e mail",
            "vorgesetzten id",
        ],
    ),
    (
        Field::Second,
        &[
            "second lead",
            "dotted line",
            "additional supervisor",
            "dotted line manager",
            "zweite leitung",
            "fachliche leitung",
            "weitere leitung",
            "fachlicher vorgesetzter",
        ],
    ),
    (
        Field::Deputy,
        &[
            "deputy",
            "substitute",
            "stand in",
            "vertretung",
            "stellvertretung",
            "stellvertreter",
            "stellvertreterin",
        ],
    ),
    (
        Field::Since,
        &[
            "start day",
            "start date",
            "hire date",
            "first day",
            "since",
            "start",
            "eintritt",
            "eintrittsdatum",
            "erster tag",
            "startdatum",
            "beginn",
            "seit",
        ],
    ),
    (
        Field::Number,
        &[
            "id",
            "employee id",
            "employee number",
            "personnel number",
            "number",
            "personalnummer",
            "nummer",
            "mitarbeiternummer",
            "mitarbeiter id",
        ],
    ),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    Name,
    First,
    Last,
    Address,
    Title,
    Department,
    Place,
    Phone,
    Lead,
    Second,
    Deputy,
    Since,
    Number,
    Roles,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub line: i32,
    pub name: String,
    pub address: String,
    pub title: String,
    pub department: String,
    pub place: String,
    pub phone: String,
    pub lead: String,
    pub second: String,
    pub deputy: String,
    pub since: String,
    pub number: String,
    pub roles: String,
}

fn field(head: &str) -> Option<Field> {
    let plain: String = head
        .chars()
        .map(|sign| if sign.is_alphanumeric() { sign } else { ' ' })
        .collect();
    let plain = text::key(&plain);
    let found = WORDS
        .iter()
        .find(|(_, words)| words.contains(&plain.as_str()));
    found.map(|(field, _)| *field)
}

pub fn rows(cells: Cells) -> Result<Vec<Row>> {
    let mut cells = cells.into_iter().zip(1..);
    let heads: Vec<Option<Field>> = match cells.next() {
        Some((head, _)) => head.iter().map(|cell| field(cell)).collect(),
        None => Vec::new(),
    };
    let has = |wanted: Field| heads.contains(&Some(wanted));
    if !(has(Field::Name) || has(Field::Last) || has(Field::First)) {
        return Err(refuse(
            "The first row has to name the columns, and one of them has to be the name",
            "Die erste Zeile muss die Spalten benennen, und eine davon muss der Name sein",
        ));
    }
    Ok(cells
        .map(|(row, line)| of_cells(&heads, row, line))
        .collect())
}

fn of_cells(heads: &[Option<Field>], cells: Vec<String>, line: i32) -> Row {
    let mut found = Row {
        line,
        ..Row::default()
    };
    let (mut first, mut last) = (String::new(), String::new());
    for (head, cell) in heads.iter().zip(cells) {
        let Some(head) = head else { continue };
        let place = match head {
            Field::Name => &mut found.name,
            Field::First => &mut first,
            Field::Last => &mut last,
            Field::Address => &mut found.address,
            Field::Title => &mut found.title,
            Field::Department => &mut found.department,
            Field::Place => &mut found.place,
            Field::Phone => &mut found.phone,
            Field::Lead => &mut found.lead,
            Field::Second => &mut found.second,
            Field::Deputy => &mut found.deputy,
            Field::Since => &mut found.since,
            Field::Number => &mut found.number,
            Field::Roles => &mut found.roles,
        };
        if place.is_empty() {
            *place = unmarked(cell);
        }
    }
    if found.name.is_empty() {
        found.name = text::clean(&format!("{first} {last}"));
    }
    found.since = day(&found.since);
    found
}

fn unmarked(cell: String) -> String {
    match cell.strip_prefix('\'') {
        Some(rest) if rest.starts_with(['=', '+', '-', '@', '\'']) => rest.to_owned(),
        _ => cell,
    }
}

fn day(text: &str) -> String {
    let parts: Vec<&str> = text.split(['.', '/']).map(str::trim).collect();
    match parts.as_slice() {
        [day, month, year] if text.contains('.') && year.len() == 4 => {
            format!("{year}-{month:0>2}-{day:0>2}")
        }
        [month, day, year] if year.len() == 4 => format!("{year}-{month:0>2}-{day:0>2}"),
        _ => text.chars().take(10).collect(),
    }
}
