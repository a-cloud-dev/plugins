use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use super::excel::{self, Cell, Sheet};
use super::{each, name_of, names_of, words_of};
use crate::language::{Speaker, pick};
use crate::paper::{Item, Kind as Asked};
use crate::quiz;
use crate::tables::Form;
use crate::work::jobs;

const EXCEL: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const MINUTE: usize = 16;
const MOST_NAME: usize = 80;
const KEPT_SECONDS: i64 = 3600;

#[data]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Xlsx,
    Csv,
}

fn minute(at: Timestamp) -> String {
    let text = at.to_string().replace('T', " ");
    text.chars().take(MINUTE).collect()
}

fn cell(item: &Item, words: String) -> Cell {
    let is_number = matches!(item.kind, Asked::Number | Asked::Scale | Asked::Stars);
    match words.parse::<f64>() {
        Ok(number) if is_number => Cell::Number(number),
        _ => Cell::Text(words),
    }
}

fn decision(german: bool, state: &str) -> &'static str {
    match state {
        "waiting" => pick(german, "Offen", "Open"),
        "asked" => pick(german, "Rückfrage", "Question"),
        "yes" => pick(german, "Genehmigt", "Agreed"),
        "no" => pick(german, "Abgelehnt", "Turned down"),
        _ => "",
    }
}

fn sheet(form: &Form, items: &[Item]) -> Result<Sheet> {
    let german = Speaker::me()?.is_german();
    let names = form.rules.names;
    let mut head = Vec::new();
    if names {
        head.push(pick(german, "Name", "Name").to_owned());
        head.push(pick(german, "Gesendet (UTC)", "Sent (UTC)").to_owned());
    }
    head.extend(items.iter().map(|item| item.title.clone()));
    let quiz = form.rules.quiz;
    let approval = form.rules.approval;
    if quiz {
        head.push(pick(german, "Punkte", "Points").to_owned());
        head.push(pick(german, "Mögliche Punkte", "Possible points").to_owned());
    }
    if approval {
        head.push(pick(german, "Genehmigung", "Approval").to_owned());
    }
    let mut kept = Vec::new();
    each(
        form,
        |_| true,
        |answer| {
            kept.push(answer.clone());
            Ok(())
        },
    )?;
    let known = names_of(kept.iter())?;
    let row = |answer: &crate::tables::Answer| {
        let mut row = Vec::new();
        if names {
            row.push(Cell::Text(name_of(&known, answer).unwrap_or_default()));
            let at = answer.sent_at.map(minute);
            row.push(Cell::Text(at.unwrap_or_default()));
        }
        row.extend(items.iter().map(|item| {
            let value = answer.given.get(&item.id);
            cell(
                item,
                value.map_or_else(String::new, |value| words_of(item, value)),
            )
        }));
        if let Some(marks) = quiz::marks(form, &answer.given, &answer.by_hand) {
            row.push(Cell::Number(f64::from(marks.got)));
            row.push(Cell::Number(f64::from(marks.of)));
        }
        if approval {
            row.push(Cell::Text(decision(german, &answer.state).to_owned()));
        }
        row
    };
    Ok(Sheet {
        rows: kept.iter().map(row).collect(),
        head,
    })
}

pub fn safe(text: &str) -> String {
    let is_risky = text.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let text = text.replace('"', "\"\"");
    let mark = if is_risky { "'" } else { "" };
    format!("\"{mark}{text}\"")
}

fn csv(sheet: &Sheet) -> Vec<u8> {
    let mut out = String::from("\u{feff}");
    let head: Vec<String> = sheet.head.iter().map(|text| safe(text)).collect();
    out.push_str(&head.join(";"));
    out.push_str("\r\n");
    for row in &sheet.rows {
        let cells = row.iter().map(|cell| match cell {
            Cell::Text(text) => safe(text),
            Cell::Number(number) => number.to_string(),
        });
        out.push_str(&cells.collect::<Vec<_>>().join(";"));
        out.push_str("\r\n");
    }
    out.into_bytes()
}

fn file_name(title: &str, ending: &str) -> String {
    let is_plain = |sign: &char| !sign.is_control() && !"/\\:*?\"<>|".contains(*sign);
    let name: String = title.chars().filter(is_plain).take(MOST_NAME).collect();
    let name = name.trim().trim_matches('.');
    let name = if name.is_empty() { "Forms" } else { name };
    format!("{name}.{ending}")
}

pub fn made(form: &Form, items: &[Item], kind: Kind) -> Result<Blob> {
    let sheet = sheet(form, items)?;
    let (bytes, ending, media) = match kind {
        Kind::Csv => (csv(&sheet), "csv", "text/csv"),
        Kind::Xlsx => (excel::of(&sheet)?, "xlsx", EXCEL),
    };
    let mut file = blobs::create(&file_name(&form.title, ending), media)?;
    for part in bytes.chunks(256 * 1024) {
        file.write(part)?;
    }
    file.finish()
}

pub fn for_download(form: &Form, items: &[Item], kind: Kind) -> Result<Blob> {
    let made = made(form, items, kind)?;
    made.keep()?;
    let gone = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + KEPT_SECONDS);
    jobs::DROP_EXPORT.at(gone).enqueue(&made.id)?;
    Ok(made)
}
