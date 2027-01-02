use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Map, Value, json};
use acloud::serve::Served;

use super::asked::{Asked, body, numbers};
use super::found::counts;
use super::marks::{INBOX, mark};
use super::{ME, answer, no, whole};
use crate::facts::Class;
use crate::folded::folded;
use crate::shelf::{self, Group};

const COLOUR: &str = "#a6cee3";
const INBOX_COLOUR: &str = "#fdbf6f";
const LEARNED: i64 = 6;

struct Label {
    id: i64,
    mark: i64,
    group: Group,
    name: String,
    parent: Option<i64>,
    colour: &'static str,
}

type Row = (
    i64,
    Option<i64>,
    String,
    String,
    Option<String>,
    Option<i64>,
    Option<String>,
);

pub struct Labels {
    rows: Vec<Label>,
}

const HEXES: [(&str, &str); 10] = [
    ("blue", "#93c5fd"),
    ("teal", "#5eead4"),
    ("green", "#86efac"),
    ("amber", "#fcd34d"),
    ("orange", "#fdba74"),
    ("red", "#fca5a5"),
    ("pink", "#f9a8d4"),
    ("violet", "#c4b5fd"),
    ("indigo", "#a5b4fc"),
    ("gray", "#d1d5db"),
];

fn hex(colour: Option<&str>) -> &'static str {
    let found = HEXES.iter().find(|(name, _)| Some(*name) == colour);
    found.map_or(COLOUR, |(_, hex)| hex)
}

fn group_of(sort: &str) -> Group {
    match sort {
        "sender" => Group::Sender,
        "kind" => Group::Kind,
        _ => Group::Tag,
    }
}

impl Labels {
    pub fn of(person: &str, is_german: bool) -> Result<Self> {
        let rows: Vec<Row> = statement(
            r#"SELECT "id", "mark", "sort", "name", "code", "parent", "colour" FROM "label"
               WHERE "person" = $1 ORDER BY "folded""#,
        )
        .bind(person.to_owned())
        .rows()?;
        let language = usize::from(is_german);
        let inbox = Label {
            id: 0,
            mark: INBOX,
            group: Group::Tag,
            name: ["To check", "Zu prüfen"][language].to_owned(),
            parent: None,
            colour: INBOX_COLOUR,
        };
        let rows = rows
            .into_iter()
            .filter_map(|(id, mark, sort, name, code, parent, colour)| {
                let class = code.as_deref().and_then(Class::coded);
                let class = class.filter(|_| name.is_empty());
                Some(Label {
                    id,
                    mark: mark?,
                    group: group_of(&sort),
                    name: class.map_or(name, |class| class.words()[language].to_owned()),
                    parent,
                    colour: hex(colour.as_deref()),
                })
            });
        Ok(Self {
            rows: std::iter::once(inbox).chain(rows).collect(),
        })
    }

    fn in_group(&self, group: Group) -> impl Iterator<Item = &Label> {
        self.rows.iter().filter(move |label| label.group == group)
    }

    pub fn id(&self, group: Group, mark: i64) -> Option<i64> {
        let found = self.in_group(group).find(|label| label.mark == mark);
        found.map(|label| label.id)
    }

    pub fn name(&self, group: Group, mark: i64) -> Option<&str> {
        let found = self.in_group(group).find(|label| label.mark == mark);
        found.map(|label| label.name.as_str())
    }

    pub fn mark(&self, id: i64) -> Option<i64> {
        let found = self.rows.iter().find(|label| label.id == id);
        found.map(|label| label.mark)
    }

    pub fn many(&self, group: Group) -> usize {
        self.in_group(group).count()
    }
}

fn slug(name: &str) -> String {
    let dashed: String = folded(name)
        .chars()
        .map(|one| if one.is_alphanumeric() { one } else { '-' })
        .collect();
    let parts = dashed.split('-').filter(|part| !part.is_empty());
    parts.collect::<Vec<_>>().join("-")
}

fn shown(labels: &Labels, label: &Label, count: i64) -> Value {
    let mut shown = json!({
        "id": label.mark,
        "slug": slug(&label.name),
        "name": label.name,
        "match": "",
        "matching_algorithm": LEARNED,
        "is_insensitive": true,
        "document_count": count,
        "owner": ME,
        "user_can_change": label.id != 0,
    });
    if label.group == Group::Tag {
        shown["color"] = json!(label.colour);
        shown["text_color"] = json!("#000000");
        shown["is_inbox_tag"] = json!(label.id == 0);
        let inner = labels
            .rows
            .iter()
            .filter(|one| one.parent == Some(label.id));
        let inner: Vec<i64> = inner.map(|one| one.mark).collect();
        shown["parent"] = json!(label.parent.and_then(|parent| labels.mark(parent)));
        shown["children"] = json!(inner);
    }
    shown
}

fn list(person: &str, group: Group, labels: &Labels, asked: &Asked) -> Result<Response> {
    let counts = counts(person)?;
    let is_wanted = |label: &&Label| {
        asked.pairs().all(|(name, value)| match name {
            "name__icontains" => folded(&label.name).contains(&folded(value)),
            "name__istartswith" => folded(&label.name).starts_with(&folded(value)),
            "name__iexact" => folded(&label.name) == folded(value),
            "id__in" => numbers(value).contains(&label.mark),
            "is_inbox_tag" => super::asked::is_on(value).is_none_or(|on| on == (label.id == 0)),
            _ => true,
        })
    };
    let of = |id: i64| counts.iter().find(|(label, _)| *label == id);
    let rows = labels.in_group(group).filter(is_wanted);
    let rows = rows.map(|label| shown(labels, label, of(label.id).map_or(0, |(_, count)| *count)));
    Ok(answer(200, &whole(rows.collect())))
}

fn one(person: &str, group: Group, labels: &Labels, mark: i64) -> Result<Response> {
    let label = labels.in_group(group).find(|label| label.mark == mark);
    let label = label.ok_or_else(Error::not_found)?;
    let counts = counts(person)?;
    let count = counts.iter().find(|(id, _)| *id == label.id);
    Ok(answer(
        200,
        &shown(labels, label, count.map_or(0, |(_, count)| *count)),
    ))
}

fn refused(sent: &Map<String, Value>, group: Group) -> Option<Response> {
    let text = |name: &str| sent.get(name).and_then(Value::as_str).unwrap_or_default();
    if !text("match").is_empty() {
        return Some(no("match", "Rules are made in Documents itself."));
    }
    let is_nested = sent.get("parent").is_some_and(|parent| !parent.is_null());
    let is_inbox = sent.get("is_inbox_tag").and_then(Value::as_bool) == Some(true);
    if group == Group::Tag && (is_nested || is_inbox) {
        return Some(no(
            "is_inbox_tag",
            "The inbox tag and tags inside tags are set in Documents itself.",
        ));
    }
    None
}

fn make(
    person: &str,
    group: Group,
    (labels, is_german): (&Labels, bool),
    request: &Served,
) -> Result<Response> {
    let sent = body(request)?;
    let name = sent.get("name").and_then(Value::as_str).unwrap_or_default();
    if name.trim().is_empty() {
        return Ok(no("name", "This field is required."));
    }
    if let Some(refusal) = refused(&sent, group) {
        return Ok(refusal);
    }
    let is_there = |label: &Label| folded(&label.name) == folded(name.trim());
    if labels.in_group(group).any(is_there) {
        return Ok(no("name", "This name is there already."));
    }
    let made = shelf::label(person, group, name)?.ok_or_else(Error::not_found)?;
    mark(person)?;
    let labels = Labels::of(person, is_german)?;
    let made = labels.rows.iter().find(|label| label.id == made);
    Ok(answer(
        201,
        &shown(&labels, made.ok_or_else(Error::not_found)?, 0),
    ))
}

pub fn labels(
    person: &str,
    (group, is_german): (Group, bool),
    rest: &[&str],
    request: &Served,
) -> Result<Response> {
    let labels = Labels::of(person, is_german)?;
    let asked = Asked::of(&request.query);
    let mark = match rest {
        [] if request.method == "GET" => return list(person, group, &labels, &asked),
        [] if request.method == "POST" => {
            return make(person, group, (&labels, is_german), request);
        }
        [mark] => mark.parse::<i64>().map_err(|_| Error::not_found())?,
        [] => return Ok(Response::empty(405)),
        _ => return Err(Error::not_found()),
    };
    let id = labels.id(group, mark).ok_or_else(Error::not_found)?;
    match request.method.as_str() {
        "GET" => one(person, group, &labels, mark),
        "PATCH" | "PUT" | "DELETE" if id == 0 => Ok(super::denied("The inbox tag stays as it is.")),
        "PATCH" | "PUT" => {
            let sent = body(request)?;
            if let Some(refusal) = refused(&sent, group) {
                return Ok(refusal);
            }
            let name = sent.get("name").and_then(Value::as_str);
            let is_new = |name: &&str| labels.name(group, mark) != Some(name.trim());
            if let Some(name) = name.filter(is_new) {
                shelf::change_label(id, name)?;
            }
            one(person, group, &Labels::of(person, is_german)?, mark)
        }
        "DELETE" => {
            shelf::drop_label(id)?;
            Ok(Response::empty(204))
        }
        _ => Ok(Response::empty(405)),
    }
}
