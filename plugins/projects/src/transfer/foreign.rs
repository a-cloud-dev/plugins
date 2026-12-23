use std::collections::HashMap;

use acloud::prelude::*;
use acloud::serde_json::{self, Value};

use crate::fail;

const TITLES: [&str; 9] = [
    "title",
    "description",
    "status",
    "type",
    "due date",
    "start date",
    "id",
    "parent issue",
    "assignee",
];

#[derive(Default)]
struct Entry {
    fields: [String; 9],
    labels: Vec<String>,
    comments: Vec<String>,
}

pub struct Table {
    pub titles: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

fn text(value: &Value, name: &str) -> String {
    match &value[name] {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        _ => String::new(),
    }
}

fn list<'a>(value: &'a Value, name: &str) -> &'a [Value] {
    value[name].as_array().map_or(&[], Vec::as_slice)
}

fn labels_of(issue: &Value) -> Vec<String> {
    let name = |label: &Value| {
        label
            .as_str()
            .map_or_else(|| text(label, "name"), str::to_owned)
    };
    list(issue, "labels").iter().map(name).collect()
}

fn checklist(entry: &Value) -> String {
    let items = list(entry, "checkItems").iter().map(|item| {
        let is_done = item["state"] == "complete";
        format!(
            "- [{}] {}",
            if is_done { "x" } else { " " },
            text(item, "name")
        )
    });
    std::iter::once(format!("### {}", text(entry, "name")))
        .chain(items)
        .collect::<Vec<_>>()
        .join("\n")
}

fn comment(day: &str, name: &str, words: &str) -> String {
    let name = name.replace(';', ",");
    format!("{day};{name};{words}")
}

fn told_on_cards(board: &Value) -> HashMap<String, Vec<String>> {
    let mut found: HashMap<String, Vec<String>> = HashMap::new();
    let actions = list(board, "actions");
    for action in actions.iter().filter(|one| one["type"] == "commentCard") {
        let name = text(&action["memberCreator"], "fullName");
        let words = text(&action["data"], "text");
        let held = found.entry(text(&action["data"]["card"], "id"));
        held.or_default()
            .push(comment(&text(action, "date"), &name, &words));
    }
    found
}

fn told_on_issue(issue: &Value) -> Vec<String> {
    let one = |entry: &Value| {
        let name = text(&entry["author"], "login");
        comment(&text(entry, "createdAt"), &name, &text(entry, "body"))
    };
    list(issue, "comments").iter().map(one).collect()
}

fn trello(board: &Value) -> Vec<Entry> {
    let open: Vec<&Value> = list(board, "lists")
        .iter()
        .filter(|entry| entry["closed"] != true)
        .collect();
    let people: HashMap<String, String> = list(board, "members")
        .iter()
        .map(|member| (text(member, "id"), text(member, "fullName")))
        .collect();
    let mut checks: HashMap<String, Vec<String>> = HashMap::new();
    for entry in list(board, "checklists") {
        let held = checks.entry(text(entry, "idCard")).or_default();
        held.push(checklist(entry));
    }
    let cards = list(board, "cards")
        .iter()
        .filter(|card| card["closed"] != true);
    let mut placed: Vec<(usize, &Value)> = cards
        .filter_map(|card| {
            let place = open.iter().position(|one| one["id"] == card["idList"])?;
            Some((place, card))
        })
        .collect();
    placed.sort_by_key(|(place, _)| *place);
    let mut said = told_on_cards(board);
    let entry = |(place, card): (usize, &Value)| {
        let id = text(card, "id");
        let mut told = vec![text(card, "desc")];
        told.extend(checks.remove(&id).unwrap_or_default());
        told.retain(|part| !part.is_empty());
        let comments = said.remove(&id).unwrap_or_default();
        let member = card["idMembers"][0].as_str().unwrap_or_default();
        Entry {
            fields: [
                text(card, "name"),
                told.join("\n\n"),
                text(open[place], "name"),
                String::new(),
                text(card, "due"),
                text(card, "start"),
                id,
                String::new(),
                people.get(member).cloned().unwrap_or_default(),
            ],
            labels: list(card, "labels")
                .iter()
                .map(|label| match text(label, "name") {
                    name if name.is_empty() => text(label, "color"),
                    name => name,
                })
                .collect(),
            comments,
        }
    };
    placed.into_iter().map(entry).collect()
}

fn github(issues: &[Value]) -> Vec<Entry> {
    issues
        .iter()
        .filter(|issue| issue["pull_request"].is_null())
        .map(|issue| {
            let kind = ["issueType", "type"].map(|name| text(&issue[name], "name"));
            let person = &issue["assignees"][0];
            let names = ["name", "login"].map(|name| text(person, name));
            Entry {
                fields: [
                    text(issue, "title"),
                    text(issue, "body"),
                    text(issue, "state"),
                    kind.into_iter().find(|k| !k.is_empty()).unwrap_or_default(),
                    String::new(),
                    String::new(),
                    text(issue, "number"),
                    text(&issue["parent"], "number"),
                    names
                        .into_iter()
                        .find(|n| !n.is_empty())
                        .unwrap_or_default(),
                ],
                labels: labels_of(issue),
                comments: told_on_issue(issue),
            }
        })
        .collect()
}

fn table(entries: Vec<Entry>) -> Table {
    let most = entries.iter().map(|entry| entry.comments.len()).max();
    let more = std::iter::repeat_n("comment", most.unwrap_or(0));
    let titles = TITLES.into_iter().chain(["labels"]).chain(more);
    let row = |entry: Entry| {
        let labels = entry.labels.join(",");
        let fields = entry.fields.into_iter().chain([labels]);
        fields.chain(entry.comments).collect()
    };
    Table {
        titles: titles.map(str::to_owned).collect(),
        rows: entries.into_iter().map(row).collect(),
    }
}

pub fn read(text: &str) -> Result<Table> {
    let unknown = || {
        fail::invalid(
            "This JSON file is neither a board of Trello nor a list of issues from GitHub.",
            "Diese JSON-Datei ist weder ein Board von Trello noch eine Liste von Issues aus GitHub.",
        )
    };
    let value: Value = serde_json::from_str(text).map_err(|_| unknown())?;
    match &value {
        Value::Array(issues) if issues.iter().all(|issue| issue["title"].is_string()) => {
            Ok(table(github(issues)))
        }
        board if board["cards"].is_array() && board["lists"].is_array() => Ok(table(trello(board))),
        _ => Err(unknown()),
    }
}
