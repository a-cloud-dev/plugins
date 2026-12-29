use acloud::prelude::*;

use super::import::ImportNote;
use super::known::{Known, old_key};
use super::numbers;
use super::sheet::Sheet;
use super::{draft, files, said, work};
use crate::fail;
use crate::tables::Project;

const MOST_SHOWN: usize = 500;
const LONGEST: usize = 60;
const TIMES: [&str; 4] = ["created", "updated", "resolved", "completed"];

pub type Loss = (String, String);

pub fn short(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.chars().count() > LONGEST {
        true => line.chars().take(LONGEST).chain(['…']).collect(),
        false => line,
    }
}

fn left_out(text: &str) -> Loss {
    (
        format!("The date “{text}” is not readable and was left out."),
        format!("Das Datum „{text}“ ist nicht lesbar und wurde weggelassen."),
    )
}

fn replaced(text: &str) -> Loss {
    (
        format!("The date “{text}” is not readable, the day of the import stands there instead."),
        format!("Das Datum „{text}“ ist nicht lesbar, stattdessen steht dort der Tag des Imports."),
    )
}

fn ahead(text: &str) -> Loss {
    (
        format!("The date “{text}” lies ahead, the day of the import stands there instead."),
        format!(
            "Das Datum „{text}“ liegt in der Zukunft, stattdessen steht dort der Tag des Imports."
        ),
    )
}

fn moments(sheet: &Sheet, row: usize, found: &mut Vec<Loss>) {
    for name in TIMES {
        let text = sheet.read(row, name);
        if text.is_empty() || sheet.days.is_open(text) {
            continue;
        }
        if sheet.days.is_ahead(text) {
            found.push(ahead(&short(text)));
        } else if !sheet.days.is_read(text) {
            match name {
                "completed" => {}
                "resolved" => found.push(left_out(&short(text))),
                _ => found.push(replaced(&short(text))),
            }
        }
    }
    for name in ["due", "start"] {
        let text = sheet.read(row, name);
        let is_lost = !text.is_empty() && !sheet.days.is_open(text);
        if is_lost && sheet.is_lenient() && !sheet.days.is_read(text) {
            found.push(left_out(&short(text)));
        }
    }
}

fn told(sheet: &Sheet, row: usize, found: &mut Vec<Loss>) {
    let undated = said::undated(sheet, row);
    found.extend(undated.map(|day| {
        let day = short(day);
        (
            format!("A comment has the date “{day}”, which is not readable. It carries the day of the import."),
            format!("Ein Kommentar hat das Datum „{day}“, das nicht lesbar ist. Er trägt den Tag des Imports."),
        )
    }));
    let older = sheet.all(row, "comment").count().saturating_sub(said::MOST);
    if older > 0 {
        found.push((
            format!(
                "The {older} oldest comments stay behind, an issue takes {}.",
                said::MOST
            ),
            format!(
                "Die {older} ältesten Kommentare bleiben zurück, ein Vorgang nimmt {} auf.",
                said::MOST
            ),
        ));
    }
}

fn worked(sheet: &Sheet, row: usize, found: &mut Vec<Loss>) {
    let unread = sheet.all(row, "work").take(work::MOST);
    let unread = unread.filter(|cell| !work::is_open(sheet, cell) && !work::is_read(sheet, cell));
    found.extend(unread.map(|cell| {
        let cell = short(cell);
        (
            format!("The logged time “{cell}” is not readable and was left out."),
            format!("Die erfasste Zeit „{cell}“ ist nicht lesbar und wurde weggelassen."),
        )
    }));
    let rest = sheet.all(row, "work").count().saturating_sub(work::MOST);
    if rest > 0 {
        found.push((
            format!(
                "The last {rest} logged times stay behind, an issue takes {}.",
                work::MOST
            ),
            format!(
                "Die letzten {rest} erfassten Zeiten bleiben zurück, ein Vorgang nimmt {} auf.",
                work::MOST
            ),
        ));
    }
}

pub fn of_row(sheet: &Sheet, row: usize) -> Vec<Loss> {
    let mut found = Vec::new();
    if draft::is_cut(sheet.read(row, "summary")) {
        found.push((
            "The title is longer than 255 characters. It was cut and stands whole at the beginning of the description.".to_owned(),
            "Der Titel ist länger als 255 Zeichen. Er wurde gekürzt und steht ganz am Anfang der Beschreibung.".to_owned(),
        ));
    }
    moments(sheet, row, &mut found);
    told(sheet, row, &mut found);
    worked(sheet, row, &mut found);
    let nowhere = files::read(sheet, row).into_iter();
    let nowhere = nowhere.filter(|file| file.address.is_none());
    found.extend(nowhere.map(|file| {
        let name = short(&file.name);
        (
            format!("The file “{name}” has no address that can be kept as a link."),
            format!("Die Datei „{name}“ hat keine Adresse, die als Link bleiben kann."),
        )
    }));
    found
}

pub fn note(row: u64, (english, german): &Loss) -> ImportNote {
    ImportNote {
        row,
        message: fail::pick(english, german),
        n: 0,
    }
}

pub fn skipped(sheet: &Sheet, known: &Known, row: usize) -> Option<Loss> {
    if known.is_repeat(row) {
        let (project, number) = old_key(sheet, row)?;
        return Some((
            format!("{project}-{number} stands in the file twice, the first row counts."),
            format!("{project}-{number} steht zweimal in der Datei, die erste Zeile zählt."),
        ));
    }
    let is_untitled = known.is_new(row) && sheet.read(row, "summary").is_empty();
    is_untitled.then(|| {
        (
            "The title is missing.".to_owned(),
            "Der Titel fehlt.".to_owned(),
        )
    })
}

pub fn all_skipped(sheet: &Sheet, known: &Known) -> Vec<ImportNote> {
    let rows = 0..sheet.rows.len();
    let found = rows.filter_map(|row| Some((row, skipped(sheet, known, row)?)));
    found
        .map(|(row, loss)| note(sheet.line(row), &loss))
        .collect()
}

pub fn renumbered() -> Loss {
    (
        "The issues get new numbers here. The search finds them by their old key too.".to_owned(),
        "Die Vorgänge bekommen hier neue Nummern. Die Suche findet sie auch mit dem alten Schlüssel.".to_owned(),
    )
}

pub fn of_file(sheet: &Sheet, rows: &[usize], is_renumbered: bool) -> Vec<ImportNote> {
    let mut found = Vec::new();
    if is_renumbered {
        found.push(renumbered());
    }
    match files::count(sheet, rows) {
        0 => {}
        1 => found.push((
            "One file is named in the export and does not come along. Its name and address stand as a link in the issue.".to_owned(),
            "Eine Datei steht im Export und kommt nicht mit. Name und Adresse stehen als Link im Vorgang.".to_owned(),
        )),
        n => found.push((
            format!("{n} files are named in the export and do not come along. Their names and addresses stand as links in the issues."),
            format!("{n} Dateien stehen im Export und kommen nicht mit. Namen und Adressen stehen als Links in den Vorgängen."),
        )),
    }
    found.iter().map(|loss| note(0, loss)).collect()
}

pub fn ahead_of(project: &Project, sheet: &Sheet, known: &Known) -> Result<Vec<ImportNote>> {
    let new = known.new_rows(sheet);
    let new: Vec<usize> = new
        .into_iter()
        .filter(|row| skipped(sheet, known, *row).is_none())
        .collect();
    let mut found = of_file(sheet, &new, numbers::is_renumbered(project, sheet, known)?);
    let rows = new.iter().flat_map(|&row| {
        let losses = of_row(sheet, row);
        losses
            .into_iter()
            .map(move |loss| note(sheet.line(row), &loss))
    });
    let mut rows = rows.peekable();
    found.extend(rows.by_ref().take(MOST_SHOWN));
    let rest = rows.count();
    if rest > 0 {
        found.push(note(
            0,
            &(
                format!("{rest} more changes like these are listed after the import."),
                format!("{rest} weitere Änderungen dieser Art stehen nach dem Import hier."),
            ),
        ));
    }
    Ok(found)
}
