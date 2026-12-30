use acloud::blobs::{self, Blob};
use acloud::prelude::*;

use super::excel::{self, Cell};
use super::picking::{self, each};
use super::{Only, name_of, names_of, words_of};
use crate::language::{Speaker, pick, refuse};
use crate::paper::{Item, Kind as Asked};
use crate::quiz;
use crate::tables::{Answer, Form};
use crate::work::jobs;

const EXCEL: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const MINUTE: usize = 16;
const MOST_NAME: usize = 80;
const BYTES_FOR_A_CELL: i64 = 200;
const MOST_BYTES: i64 = 15_000_000;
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

fn head_of(form: &Form, items: &[Item], german: bool) -> Vec<String> {
    let mut head = Vec::new();
    if form.rules.names {
        head.push(pick(german, "Name", "Name").to_owned());
        head.push(pick(german, "Gesendet (UTC)", "Sent (UTC)").to_owned());
    }
    head.extend(items.iter().map(|item| item.title.clone()));
    if form.rules.quiz {
        head.push(pick(german, "Punkte", "Points").to_owned());
        head.push(pick(german, "Mögliche Punkte", "Possible points").to_owned());
    }
    if form.rules.approval {
        head.push(pick(german, "Genehmigung", "Approval").to_owned());
    }
    head
}

fn row_of(
    form: &Form,
    items: &[Item],
    known: &[(String, String)],
    german: bool,
    answer: &Answer,
) -> Vec<Cell> {
    let mut row = Vec::new();
    if form.rules.names {
        row.push(Cell::Text(name_of(known, answer).unwrap_or_default()));
        row.push(Cell::Text(answer.sent_at.map(minute).unwrap_or_default()));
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
    if form.rules.approval {
        row.push(Cell::Text(decision(german, &answer.state).to_owned()));
    }
    row
}

pub fn safe(text: &str) -> String {
    let is_risky = text.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let text = text.replace('"', "\"\"");
    let mark = if is_risky { "'" } else { "" };
    format!("\"{mark}{text}\"")
}

fn line(out: &mut String, row: &[Cell]) {
    for (place, cell) in row.iter().enumerate() {
        if place > 0 {
            out.push(';');
        }
        match cell {
            Cell::Text(text) => out.push_str(&safe(text)),
            Cell::Number(number) => out.push_str(&number.to_string()),
        }
    }
    out.push_str("\r\n");
}

fn written(form: &Form, items: &[Item], kind: Kind, only: &Only) -> Result<Vec<u8>> {
    let german = Speaker::me()?.is_german();
    let head = head_of(form, items, german);
    let mut out = match kind {
        Kind::Csv => {
            let head: Vec<String> = head.iter().map(|text| safe(text)).collect();
            format!("\u{feff}{}\r\n", head.join(";"))
        }
        Kind::Xlsx => excel::begun(&head),
    };
    each(form, only, |answers| {
        let known = names_of(answers.iter())?;
        for answer in answers {
            let row = row_of(form, items, &known, german, answer);
            match kind {
                Kind::Csv => line(&mut out, &row),
                Kind::Xlsx => excel::row(&mut out, &row)?,
            }
        }
        Ok(())
    })?;
    match kind {
        Kind::Csv => Ok(out.into_bytes()),
        Kind::Xlsx => excel::ended(out),
    }
}

fn file_name(title: &str, ending: &str) -> String {
    let is_plain = |sign: &char| !sign.is_control() && !"/\\:*?\"<>|".contains(*sign);
    let name: String = title.chars().filter(is_plain).take(MOST_NAME).collect();
    let name = name.trim().trim_matches('.');
    let name = if name.is_empty() { "Forms" } else { name };
    format!("{name}.{ending}")
}

pub fn fits(form: &Form, items: &[Item], only: &Only) -> Result<()> {
    let (count, bytes) = picking::size(form.id, only)?;
    let cells = count.saturating_mul(i64::try_from(items.len()).unwrap_or(i64::MAX));
    if cells.saturating_mul(BYTES_FOR_A_CELL).saturating_add(bytes) <= MOST_BYTES {
        return Ok(());
    }
    Err(refuse(
        "This is too much for one file. Choose only certain answers and save them in parts.",
        "Das ist zu viel für eine Datei. Wähle nur bestimmte Antworten und speichere sie in Teilen.",
    ))
}

pub fn made(form: &Form, items: &[Item], kind: Kind, only: &Only) -> Result<Blob> {
    fits(form, items, only)?;
    let bytes = written(form, items, kind, only)?;
    let (ending, media) = match kind {
        Kind::Csv => ("csv", "text/csv"),
        Kind::Xlsx => ("xlsx", EXCEL),
    };
    let mut file = blobs::create(&file_name(&form.title, ending), media)?;
    for part in bytes.chunks(256 * 1024) {
        file.write(part)?;
    }
    file.finish()
}

pub fn for_download(form: &Form, items: &[Item], kind: Kind, only: &Only) -> Result<Blob> {
    let made = made(form, items, kind, only)?;
    made.keep()?;
    let gone = Timestamp::from_unix_seconds(Timestamp::now().unix_seconds() + KEPT_SECONDS);
    jobs::DROP_EXPORT.at(gone).enqueue(&made.id)?;
    Ok(made)
}
