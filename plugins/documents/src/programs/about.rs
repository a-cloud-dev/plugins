use std::collections::BTreeMap;

use acloud::Actor;
use acloud::db::statement;
use acloud::prelude::*;
use acloud::serde_json::{Map, Value, json};

use super::labels::Labels;
use super::marks::INBOX;
use super::{ME, address, answer, whole};
use crate::format::media;
use crate::shelf::{Group, Order, Show, Wanted, mine, state, views as kept};
use crate::source::{fresh, look};

const PLACES: [&str; 14] = [
    "correspondents",
    "custom_fields",
    "document_types",
    "documents",
    "groups",
    "saved_views",
    "statistics",
    "storage_paths",
    "tags",
    "tasks",
    "trash",
    "ui_settings",
    "users",
    "workflows",
];
const RIGHTS: [&str; 24] = [
    "view_document",
    "add_document",
    "change_document",
    "delete_document",
    "view_note",
    "add_note",
    "delete_note",
    "view_history",
    "view_correspondent",
    "add_correspondent",
    "change_correspondent",
    "delete_correspondent",
    "view_documenttype",
    "add_documenttype",
    "change_documenttype",
    "delete_documenttype",
    "view_tag",
    "add_tag",
    "change_tag",
    "delete_tag",
    "view_savedview",
    "view_paperlesstask",
    "view_uisettings",
    "view_user",
];

pub fn places() -> Result<Response> {
    let home = address()?;
    let places = PLACES.map(|place| (place.to_owned(), json!(format!("{home}/{place}/"))));
    Ok(answer(
        200,
        &Value::Object(places.into_iter().collect::<Map<_, _>>()),
    ))
}

fn user(me: &Actor) -> Value {
    json!({
        "id": ME,
        "username": me.account.clone().unwrap_or_else(|| me.name.clone()),
        "first_name": me.name,
        "last_name": "",
        "is_active": true,
        "is_staff": false,
        "is_superuser": false,
        "groups": [],
        "user_permissions": RIGHTS,
    })
}

fn formats(person: &str) -> Result<Vec<Value>> {
    let ends: Vec<(String, i64)> = statement(concat!(
        mine!(),
        r#" SELECT split_part(lower("name"), '.', -1), count(*) FROM "mine" GROUP BY 1 LIMIT 1000"#
    ))
    .bind(person.to_owned())
    .bind(fresh())
    .rows()?;
    let mut counts: BTreeMap<&str, i64> = BTreeMap::new();
    for (end, many) in ends {
        *counts.entry(media(&format!("x.{end}"))).or_default() += many;
    }
    let told = counts.into_iter();
    Ok(told
        .map(|(kind, many)| json!({ "mime_type": kind, "mime_type_count": many }))
        .collect())
}

fn numbers(person: &str) -> Result<Value> {
    look()?;
    let state = state(person)?;
    let labels = Labels::of(person, false)?;
    Ok(json!({
        "documents_total": state.all,
        "documents_inbox": state.open,
        "inbox_tag": INBOX,
        "inbox_tags": [INBOX],
        "document_file_type_counts": formats(person)?,
        "tag_count": labels.many(Group::Tag),
        "correspondent_count": labels.many(Group::Sender),
        "document_type_count": labels.many(Group::Kind),
        "storage_path_count": 0,
    }))
}

pub fn rest(me: &Actor, place: &[&str]) -> Result<Response> {
    let told = match place {
        ["ui_settings"] => json!({
            "user": user(me),
            "settings": {},
            "permissions": RIGHTS,
        }),
        ["statistics"] => numbers(&me.id)?,
        ["users"] => whole(vec![user(me)]),
        ["users", "1"] => user(me),
        ["storage_paths" | "custom_fields" | "groups" | "workflows"] => whole(Vec::new()),
        _ => return Err(Error::not_found()),
    };
    Ok(answer(200, &told))
}

fn rules(wanted: &Wanted, labels: &Labels) -> Option<Vec<Value>> {
    let is_plain = matches!(wanted.show, None | Some(Show::All | Show::Open));
    let is_without = [wanted.sender, wanted.kind, wanted.tag].contains(&Some(0));
    if !is_plain
        || is_without
        || wanted.place.is_some()
        || wanted.class.is_some()
        || wanted.own.is_some()
    {
        return None;
    }
    let mark = |id: Option<i64>| {
        let mark = id.and_then(|id| labels.mark(id));
        mark.map(|mark| mark.to_string())
    };
    let words = Some(wanted.words.clone()).filter(|words| !words.is_empty());
    let is_open = (wanted.show == Some(Show::Open)).then(|| "true".to_owned());
    let rules = [
        (3, mark(wanted.sender)),
        (4, mark(wanted.kind)),
        (5, is_open),
        (6, mark(wanted.tag)),
        (20, words),
        (43, wanted.to.clone()),
        (44, wanted.from.clone()),
    ];
    let rules = rules
        .into_iter()
        .filter_map(|(kind, value)| Some(json!({ "rule_type": kind, "value": value? })));
    Some(rules.collect())
}

pub fn views(person: &str, is_german: bool, version: i64) -> Result<Response> {
    let labels = Labels::of(person, is_german)?;
    let marks: Vec<(i64, i64)> =
        statement(r#"SELECT "id", "mark" FROM "view" WHERE "person" = $1 AND "mark" IS NOT NULL"#)
            .bind(person.to_owned())
            .rows()?;
    let rows = kept(person)?.into_iter().filter_map(|view| {
        let (_, mark) = marks.iter().find(|(id, _)| *id == view.id)?;
        let (field, is_back) = match view.wanted.order {
            Some(Order::Name) => ("title", false),
            Some(Order::Oldest) => ("created", false),
            Some(Order::Added) => ("added", true),
            _ => ("created", true),
        };
        let mut shown = json!({
            "id": mark,
            "name": view.name,
            "sort_field": field,
            "sort_reverse": is_back,
            "filter_rules": rules(&view.wanted, &labels)?,
            "page_size": null,
            "display_mode": null,
            "display_fields": null,
            "owner": ME,
            "user_can_change": false,
        });
        if version == 9 {
            shown["show_on_dashboard"] = json!(false);
            shown["show_in_sidebar"] = json!(true);
        }
        Some(shown)
    });
    Ok(answer(200, &whole(rows.collect())))
}
