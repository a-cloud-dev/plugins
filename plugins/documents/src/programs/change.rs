use acloud::prelude::*;
use acloud::serde_json::{Map, Value, json};
use acloud::serve::Served;

use super::asked::{Asked, body};
use super::found::Found;
use super::labels::Labels;
use super::papers::{one, told};
use super::{ME, answer, no};
use crate::archive::{self, Given};
use crate::inbox;
use crate::shelf::{self, Fields, Group};

const AT_ONCE: usize = 200;

type Sent = Map<String, Value>;

fn refused(one: &Found, sent: &Sent) -> Option<Response> {
    let is_set = |name: &str| sent.get(name).is_some_and(|value| !value.is_null());
    let is_filled = |name: &str| {
        let list = sent.get(name).and_then(Value::as_array);
        list.is_some_and(|list| !list.is_empty())
    };
    let title = sent.get("title").and_then(Value::as_str);
    if title.is_some_and(|title| title.trim() != one.title()) {
        return Some(no(
            "title",
            "The title is the name of the file. Rename it in Files.",
        ));
    }
    if is_set("storage_path") {
        return Some(no("storage_path", "Documents does not have this yet."));
    }
    if is_filled("custom_fields") {
        return Some(no("custom_fields", "Fields cannot be set from here yet."));
    }
    let owner = sent.get("owner").filter(|owner| !owner.is_null());
    if owner.is_some_and(|owner| owner.as_i64() != Some(ME)) || is_shared(sent) {
        return Some(no("set_permissions", "Files are shared in Files."));
    }
    None
}

fn is_shared(sent: &Sent) -> bool {
    let rights = sent.get("set_permissions").and_then(Value::as_object);
    let lists = rights.into_iter().flat_map(|rights| rights.values());
    let lists = lists
        .filter_map(Value::as_object)
        .flat_map(|one| one.values());
    lists
        .filter_map(Value::as_array)
        .any(|list| !list.is_empty())
}

fn named(
    labels: &Labels,
    group: Group,
    (sent, name): (&Sent, &str),
    now: Option<Option<i64>>,
) -> Result<Option<String>> {
    let Some(value) = sent.get(name) else {
        return Ok(None);
    };
    let mark = value.as_i64();
    if now.is_some_and(|now| mark == now.and_then(|now| labels.mark(now))) {
        return Ok(None);
    }
    let Some(mark) = mark else {
        return Ok(Some(String::new()));
    };
    let found = labels.name(group, mark).map(str::to_owned);
    let unknown = || Error::invalid(format!("{name}: there is no {mark}"));
    found.map(Some).ok_or_else(unknown)
}

fn marks(value: &Value) -> Vec<i64> {
    let list = value.as_array().map(Vec::as_slice).unwrap_or_default();
    list.iter().map(|one| one.as_i64().unwrap_or(-1)).collect()
}

fn known_tags(labels: &Labels, marks: &[i64]) -> Result<Vec<i64>> {
    let id = |mark: &i64| {
        let unknown = || Error::invalid(format!("tags: there is no {mark}"));
        labels.id(Group::Tag, *mark).ok_or_else(unknown)
    };
    marks.iter().map(id).collect()
}

fn put_tags(ids: &[i64], labels: &Labels, tags: &[i64], is_on: bool) -> Result<()> {
    for tag in tags {
        let mark = labels.mark(*tag).unwrap_or(-1);
        match (*tag, labels.name(Group::Tag, mark)) {
            (0, _) if is_on => inbox::reopen(ids)?,
            (0, _) => shelf::confirm(ids)?,
            (_, Some(name)) => shelf::tag(ids, name, is_on)?,
            _ => {}
        }
    }
    Ok(())
}

fn change_tags(one: &Found, labels: &Labels, wanted: &[i64]) -> Result<()> {
    let new: Vec<i64> = wanted
        .iter()
        .copied()
        .filter(|tag| !one.tags.contains(tag))
        .collect();
    let mut old: Vec<i64> = one
        .tags
        .iter()
        .copied()
        .filter(|tag| !wanted.contains(tag))
        .collect();
    old.sort_unstable_by_key(|tag| *tag == 0);
    put_tags(&[one.id], labels, &new, true)?;
    put_tags(&[one.id], labels, &old, false)
}

fn written(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        value => value.to_string(),
    }
}

pub fn refused_number(id: Option<i64>, value: &Value) -> Result<Option<Response>> {
    let refused = |why: &str| Ok(Some(no("archive_serial_number", why)));
    if archive::archive(&me()?.id)?.is_none() {
        return refused("Switch on archive numbers in Documents first.");
    }
    match archive::weigh(id, &written(value))? {
        Given::Kept => Ok(None),
        Given::Taken => refused("Document with this Archive serial number already exists."),
        Given::Wrong => refused("A valid integer is required."),
    }
}

pub fn give_number(id: i64, value: &Value) -> Result<()> {
    archive::give(id, &written(value)).map(|_| ())
}

pub fn document(person: &str, labels: &Labels, now: &Found, sent: &Sent) -> Result<Response> {
    if let Some(refusal) = refused(now, sent) {
        return Ok(refusal);
    }
    let number = sent.get("archive_serial_number");
    if let Some(number) = number.filter(|value| **value != json!(now.archived)) {
        if let Some(refusal) = refused_number(Some(now.id), number)? {
            return Ok(refusal);
        }
        give_number(now.id, number)?;
    }
    let day = sent.get("created").or_else(|| sent.get("created_date"));
    let day = day
        .and_then(Value::as_str)
        .map(|day| day.chars().take(10).collect());
    let fields = Fields {
        sender: named(
            labels,
            Group::Sender,
            (sent, "correspondent"),
            Some(now.sender),
        )?,
        kind: named(labels, Group::Kind, (sent, "document_type"), Some(now.kind))?,
        date: day.filter(|day: &String| *day != now.day),
        ..Fields::default()
    };
    if fields.sender.is_some() || fields.kind.is_some() || fields.date.is_some() {
        shelf::set_fields(&[now.id], &fields)?;
    }
    if let Some(tags) = sent.get("tags") {
        change_tags(now, labels, &known_tags(labels, &marks(tags))?)?;
    } else if sent.get("remove_inbox_tags").and_then(Value::as_bool) == Some(true) && now.is_open()
    {
        shelf::confirm(&[now.id])?;
    }
    told(&one(person, labels, now.mark)?, labels, &Asked::of(""))
}

pub fn several(person: &str, is_german: bool, request: &Served) -> Result<Response> {
    if request.method != "POST" {
        return Ok(Response::empty(405));
    }
    let labels = Labels::of(person, is_german)?;
    let sent = body(request)?;
    let wanted = sent.get("documents").map(marks).unwrap_or_default();
    if wanted.is_empty() || wanted.len() > AT_ONCE {
        return Ok(no("documents", "Send 1 to 200 documents at once."));
    }
    let nothing = Map::new();
    let more = sent
        .get("parameters")
        .and_then(Value::as_object)
        .unwrap_or(&nothing);
    let list = |name: &str| known_tags(&labels, &more.get(name).map(marks).unwrap_or_default());
    let tag = more.get("tag").and_then(Value::as_i64);
    let tag = known_tags(&labels, &tag.into_iter().collect::<Vec<_>>())?;
    let is_leaving = sent.get("method").and_then(Value::as_str) == Some("delete");
    let mut fields = Fields::default();
    let (add, remove) = match sent
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default()
    {
        "set_correspondent" => {
            fields.sender = named(&labels, Group::Sender, (more, "correspondent"), None)?;
            (Vec::new(), Vec::new())
        }
        "set_document_type" => {
            fields.kind = named(&labels, Group::Kind, (more, "document_type"), None)?;
            (Vec::new(), Vec::new())
        }
        "delete" => (Vec::new(), Vec::new()),
        "add_tag" => (tag, Vec::new()),
        "remove_tag" => (Vec::new(), tag),
        "modify_tags" => (list("add_tags")?, list("remove_tags")?),
        _ => return Ok(no("method", "Documents does not have this yet.")),
    };
    let mut ids = Vec::new();
    for mark in wanted {
        ids.push(one(person, &labels, mark)?.id);
    }
    if fields.sender.is_some() || fields.kind.is_some() {
        shelf::set_fields(&ids, &fields)?;
    }
    if is_leaving {
        shelf::set_away(&ids, true)?;
    }
    put_tags(&ids, &labels, &add, true)?;
    put_tags(&ids, &labels, &remove, false)?;
    Ok(answer(200, &acloud::serde_json::json!({ "result": "OK" })))
}
