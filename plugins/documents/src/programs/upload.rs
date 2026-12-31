use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};
use acloud::serve::Served;

use super::form::{Sent, form};
use super::labels::Labels;
use super::marks::mark;
use super::{answer, change, no, tasks};
use crate::inbox::{bring_one, ending};
use crate::queue::MOST_BYTES;
use crate::shelf::{self, Fields, Group};

const LONGEST: usize = 150;
const NO_INBOX: [&str; 2] = [
    "Choose an inbox folder in Documents first.",
    "Wähle zuerst in Dokumente einen Eingangsordner.",
];
const NOT_READ: [&str; 2] = [
    "Documents takes PDF files, pictures and Office files.",
    "Dokumente nimmt PDF-Dateien, Bilder und Office-Dateien.",
];
const TOO_LARGE: [&str; 2] = [
    "Files up to 30 MB can be read.",
    "Dateien bis 30 MB können gelesen werden.",
];

fn name_of(sent: &Sent) -> String {
    let given = sent.get("title").unwrap_or(&sent.name);
    let last = if sent.get("title").is_some() {
        given
    } else {
        given.rsplit(['/', '\\']).next().unwrap_or_default()
    };
    let is_fine = |one: &char| !one.is_control() && !"/\\:*?\"<>|".contains(*one);
    let name: String = last.chars().filter(is_fine).take(LONGEST).collect();
    let name = name.trim().trim_start_matches('.');
    if name.is_empty() {
        "Scan".to_owned()
    } else {
        name.to_owned()
    }
}

fn wanted(sent: &Sent, labels: &Labels) -> Result<(Fields, Vec<String>)> {
    let name = |group: Group, field: &str, value: &str| {
        let mark = value.trim().parse().unwrap_or(-1);
        let found = labels.name(group, mark).map(str::to_owned);
        found.ok_or_else(|| Error::invalid(format!("{field}: there is no {value}")))
    };
    let of = |group: Group, field: &str| {
        let value = sent.get(field);
        value.map(|value| name(group, field, value)).transpose()
    };
    let fields = Fields {
        sender: of(Group::Sender, "correspondent")?,
        kind: of(Group::Kind, "document_type")?,
        date: sent
            .get("created")
            .map(|day| day.chars().take(10).collect()),
        ..Fields::default()
    };
    let tags = sent
        .fields
        .iter()
        .filter(|(field, value)| field == "tags" && !value.is_empty());
    let tags = tags.filter(|(_, value)| value.trim() != super::marks::INBOX.to_string());
    let tags = tags.map(|(_, value)| name(Group::Tag, "tags", value));
    Ok((fields, tags.collect::<Result<_>>()?))
}

pub fn upload(person: &str, is_german: bool, request: &Served) -> Result<Response> {
    if request.method != "POST" {
        return Ok(Response::empty(405));
    }
    let say = |words: [&str; 2]| Ok(no("document", words[usize::from(is_german)]));
    let sent = form(request)?;
    let Some(file) = &sent.file else {
        return Ok(no("document", "This field is required."));
    };
    for name in ["storage_path", "custom_fields"] {
        if sent
            .get(name)
            .is_some_and(|value| !matches!(value, "[]" | "{}" | "null"))
        {
            return Ok(no(name, "Documents does not have this yet."));
        }
    }
    let Some(end) = ending(&sent.name, file)? else {
        return say(NOT_READ);
    };
    if file.size > MOST_BYTES {
        return say(TOO_LARGE);
    }
    let asked = sent.get("archive_serial_number").map(|text| json!(text));
    if let Some(asked) = &asked
        && let Some(refusal) = change::refused_number(None, asked)?
    {
        return Ok(refusal);
    }
    let (fields, tags) = wanted(&sent, &Labels::of(person, is_german)?)?;
    let Some(entry) = bring_one(person, (&name_of(&sent), &end), file)? else {
        return say(NO_INBOX);
    };
    mark(person)?;
    let made: Option<(i64, i64)> = statement(
        r#"SELECT d."id", d."mark" FROM "document" d JOIN "paper" w ON w."id" = d."paper"
           WHERE d."person" = $1 AND w."file" = $2 AND d."mark" IS NOT NULL"#,
    )
    .bind(person.to_owned())
    .bind(entry)
    .one()?;
    let (id, number) = made.ok_or_else(|| Error::conflict("the file could not be taken in"))?;
    if let Some(asked) = &asked {
        change::give_number(id, asked)?;
    }
    if fields.sender.is_some() || fields.kind.is_some() || fields.date.is_some() {
        shelf::set_fields(&[id], &fields)?;
    }
    for tag in tags {
        shelf::tag(&[id], &tag, true)?;
    }
    let task: Value = json!(tasks::name(number));
    Ok(answer(200, &task))
}
