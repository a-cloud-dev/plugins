use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::archive::{Numbers, archive};
use crate::due::{Due, dues};
use crate::notes::notes;
use crate::own::{Held, OwnField, Sort, fields, held};
use crate::pieces::by_many;
use crate::shelf::{About, Group, Hit, Named, about, groups};

const MARK: char = '\u{feff}';

const HEADS: [[&str; 2]; 13] = [
    ["Datei", "File"],
    ["Absender", "Sender"],
    ["Art", "Kind"],
    ["Datum", "Date"],
    ["Betrag", "Amount"],
    ["Währung", "Currency"],
    ["Nummer", "Number"],
    ["Schlagwörter", "Tags"],
    ["Archivnummer", "Archive number"],
    ["Frist", "Deadline"],
    ["Notizen", "Notes"],
    ["Seiten", "Pages"],
    ["Geprüft", "Checked"],
];

fn cell(text: &str, comma: char) -> String {
    let is_risky = text.starts_with(['=', '+', '-', '@', '\t', '\r'])
        && text.parse::<f64>().is_err()
        && text.replace(',', ".").parse::<f64>().is_err();
    let text = if is_risky {
        format!("'{text}")
    } else {
        text.to_owned()
    };
    if text.contains([comma, '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text
    }
}

fn decimal(cents: i64, is_german: bool) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.unsigned_abs();
    let dot = if is_german { ',' } else { '.' };
    format!("{sign}{}{dot}{:02}", cents / 100, cents % 100)
}

fn tags(ids: &[i64]) -> Result<BTreeMap<i64, Vec<String>>> {
    let rows: Vec<(i64, Json<Vec<String>>)> = by_many(ids, |ids| {
        statement(
        r#"SELECT t."document", jsonb_agg(l."name" ORDER BY l."folded") FROM "tagged" t JOIN "label" l ON l."id" = t."label"
           WHERE t."document" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)
           GROUP BY t."document""#,
    )
    .bind(Json(ids))
    .rows()
    })?;
    Ok(rows
        .into_iter()
        .map(|(document, names)| (document, names.0))
        .collect())
}

fn numbers(person: &str, ids: &[i64]) -> Result<BTreeMap<i64, String>> {
    let Some(Numbers { prefix, .. }) = archive(person)? else {
        return Ok(BTreeMap::new());
    };
    let rows: Vec<(i64, i64)> = statement(
        r#"SELECT "id", "archived" FROM "document" WHERE "archived" IS NOT NULL
             AND "id" IN (SELECT e::bigint FROM jsonb_array_elements_text($1) AS e)"#,
    )
    .bind(Json(ids.to_vec()))
    .rows()?;
    let named = rows
        .into_iter()
        .map(|(id, number)| (id, format!("{prefix}{number:05}")));
    Ok(named.collect())
}

fn shown(field: &OwnField, text: &str, is_german: bool) -> String {
    let yes = if is_german { "ja" } else { "yes" };
    let no = if is_german { "nein" } else { "no" };
    match field.sort {
        Sort::Truth => if text == "yes" { yes } else { no }.to_owned(),
        Sort::Choice => {
            let choice = field.choices.iter().find(|one| one.id.to_string() == text);
            choice.map(|one| one.name.clone()).unwrap_or_default()
        }
        Sort::Number | Sort::Money if is_german => text.replace('.', ","),
        _ => text.to_owned(),
    }
}

struct Names {
    senders: Vec<Named>,
    kinds: Vec<Named>,
    is_german: bool,
}

impl Names {
    fn of(&self, group: Group, id: Option<i64>, about: &About) -> String {
        let (names, read) = match group {
            Group::Sender => (&self.senders, None),
            _ => (&self.kinds, about.class),
        };
        let word =
            |class: crate::facts::Class| class.words()[usize::from(self.is_german)].to_owned();
        let name = names.iter().find(|one| Some(one.id) == id);
        match name {
            Some(one) if one.name.is_empty() => one.code.map(word).unwrap_or_default(),
            Some(one) => one.name.clone(),
            None => match group {
                Group::Sender => about.named.clone().unwrap_or_default(),
                _ => read.map(word).unwrap_or_default(),
            },
        }
    }
}

struct Sheet {
    names: Names,
    own: Vec<OwnField>,
    told: BTreeMap<i64, About>,
    values: BTreeMap<i64, Vec<Held>>,
    tags: BTreeMap<i64, Vec<String>>,
    numbers: BTreeMap<i64, String>,
    dues: BTreeMap<i64, Due>,
    notes: BTreeMap<i64, Vec<String>>,
}

impl Sheet {
    fn of(ids: &[i64], is_german: bool) -> Result<Self> {
        let person = me()?.id;
        let all = groups(&person)?;
        let mut noted: BTreeMap<i64, Vec<String>> = BTreeMap::new();
        for (document, note) in notes(ids)? {
            noted.entry(document).or_default().push(note.text);
        }
        let own = fields(&person)?.into_iter();
        Ok(Self {
            names: Names {
                senders: all.senders,
                kinds: all.kinds,
                is_german,
            },
            own: own.filter(|one| one.sort != Sort::Link).collect(),
            told: about(ids)?,
            values: held(ids)?,
            tags: tags(ids)?,
            numbers: numbers(&person, ids)?,
            dues: dues(ids)?,
            notes: noted,
        })
    }

    fn heads(&self) -> Vec<String> {
        let at = usize::from(!self.names.is_german);
        let heads = HEADS.iter().map(|names| names[at].to_owned());
        heads
            .chain(self.own.iter().map(|one| one.name.clone()))
            .collect()
    }

    fn cells(&mut self, hit: &Hit, file: String) -> Vec<String> {
        let is_german = self.names.is_german;
        let about = self.told.remove(&hit.id).unwrap_or_default();
        let sure = match (about.checked, is_german) {
            (true, true) => "ja",
            (true, false) => "yes",
            (false, true) => "nein",
            (false, false) => "no",
        };
        let amount = about.amount.map(|cents| decimal(cents, is_german));
        let due = self.dues.remove(&hit.id).map(|due| due.day);
        let mut cells = vec![
            file,
            self.names.of(Group::Sender, hit.sender, &about),
            self.names.of(Group::Kind, hit.kind, &about),
            if about.dated {
                hit.date.clone()
            } else {
                String::new()
            },
            amount.unwrap_or_default(),
            about.amount.and(about.currency.clone()).unwrap_or_default(),
            about.number.clone().unwrap_or_default(),
            self.tags.remove(&hit.id).unwrap_or_default().join(", "),
            self.numbers.remove(&hit.id).unwrap_or_default(),
            due.unwrap_or_default(),
            self.notes.remove(&hit.id).unwrap_or_default().join("\n"),
            hit.pages.to_string(),
            sure.to_owned(),
        ];
        let values = self.values.remove(&hit.id).unwrap_or_default();
        cells.extend(self.own.iter().map(|field| {
            let held = values.iter().find(|one| one.field == field.id);
            held.map(|one| shown(field, &one.text, is_german))
                .unwrap_or_default()
        }));
        cells
    }
}

pub fn table(hits: &[Hit], files: &BTreeMap<i64, String>, is_german: bool) -> Result<String> {
    let ids: Vec<i64> = hits.iter().map(|hit| hit.id).collect();
    let mut sheet = Sheet::of(&ids, is_german)?;
    let comma = if is_german { ';' } else { ',' };
    let line = |cells: &[String]| {
        let cells: Vec<String> = cells.iter().map(|text| cell(text, comma)).collect();
        format!("{}\r\n", cells.join(&comma.to_string()))
    };
    let mut text = MARK.to_string();
    text.push_str(&line(&sheet.heads()));
    for hit in hits {
        let file = files.get(&hit.id).unwrap_or(&hit.name).clone();
        text.push_str(&line(&sheet.cells(hit, file)));
    }
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::{cell, decimal};

    #[test]
    fn a_cell_never_becomes_a_formula_or_a_second_cell() {
        assert_eq!(cell("=1+1", ';'), "'=1+1");
        assert_eq!(cell("@x;y", ';'), "\"'@x;y\"");
        assert_eq!(cell("-12,50", ';'), "-12,50");
        assert_eq!(cell("Haus \"Nord\"", ','), "\"Haus \"\"Nord\"\"\"");
        assert_eq!(decimal(-1_205, true), "-12,05");
        assert_eq!(decimal(130_900, false), "1309.00");
    }
}
