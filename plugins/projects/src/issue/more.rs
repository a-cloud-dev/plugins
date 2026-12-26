use std::collections::HashMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::rows::IssueRow;
use crate::names::Names;

pub const OWN: &str = "own:";
const LETTERS: usize = 200;
const AT_ONCE: usize = 400;
const ASKED: [&str; 4] = ["components", "versions", "sprint", "reporter"];

#[acloud::data]
#[derive(Clone)]
pub struct OwnCell {
    pub name: String,
    pub kind: String,
    pub value: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

#[acloud::data]
#[derive(Clone)]
pub struct More {
    #[serde(default)]
    pub reporter: Option<String>,
    pub sprint: Option<String>,
    pub components: Vec<String>,
    pub versions: Vec<String>,
    pub own: Vec<OwnCell>,
}

const MORE: &str = r#"SELECT i."id", jsonb_build_object(
    'sprint', (SELECT s."name" FROM "sprint" s WHERE s."id" = i."sprint_id"),
    'components', (SELECT coalesce(jsonb_agg(c."name" ORDER BY c."name"), '[]'::jsonb)
      FROM "issue_component" b JOIN "component" c ON c."id" = b."component_id" WHERE b."issue_id" = i."id"),
    'versions', (SELECT coalesce(jsonb_agg(f."name" ORDER BY f."name"), '[]'::jsonb)
      FROM "issue_version" b JOIN "fix_version" f ON f."id" = b."version_id" WHERE b."issue_id" = i."id"),
    'own', (SELECT coalesce(jsonb_agg(jsonb_build_object('name', f."name", 'kind', f."kind",
        'unit', CASE f."kind" WHEN 'number' THEN f."options" ->> 0 END, 'value',
        CASE f."kind" WHEN 'paragraph' THEN to_jsonb(left(v."value" #>> '{}', 201)) ELSE v."value" END) ORDER BY f."id"), '[]'::jsonb)
      FROM "issue_value" v JOIN "custom_field" f ON f."id" = v."field_id" WHERE v."issue_id" = i."id"))
  FROM "issue" i WHERE i."id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[]))"#;

fn is_person(kind: &str) -> bool {
    kind == "user" || kind == "people"
}

fn people(cell: &OwnCell) -> Vec<String> {
    match &cell.value {
        Value::String(id) => vec![id.clone()],
        Value::Array(all) => all
            .iter()
            .filter_map(|one| one.as_str().map(str::to_owned))
            .collect(),
        _ => Vec::new(),
    }
}

fn told(cell: &mut OwnCell, names: &Names) {
    if is_person(&cell.kind) {
        let found: Vec<String> = people(cell).iter().filter_map(|id| names.get(id)).collect();
        cell.value = json!(found);
    } else if let Value::String(text) = &cell.value
        && text.chars().count() > LETTERS
    {
        let short: String = text.chars().take(LETTERS).collect();
        cell.value = json!(format!("{short}…"));
    }
}

fn held(rows: &[IssueRow]) -> Result<HashMap<i64, More>> {
    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let mut held = HashMap::new();
    for some in ids.chunks(AT_ONCE) {
        let found: Vec<(i64, Json<More>)> =
            acloud::db::statement(MORE).bind(Json(json!(some))).rows()?;
        held.extend(found.into_iter().map(|(id, Json(more))| (id, more)));
    }
    Ok(held)
}

pub fn fill(rows: &mut [IssueRow]) -> Result<()> {
    let mut held = held(rows)?;
    let cells = held.values().flat_map(|more| &more.own);
    let mut ids: Vec<String> = cells
        .filter(|cell| is_person(&cell.kind))
        .flat_map(people)
        .collect();
    ids.extend(rows.iter().filter_map(|row| row.reporter_id.clone()));
    let names = Names::load(ids)?;
    for row in rows {
        let Some(mut more) = held.remove(&row.id) else {
            continue;
        };
        more.reporter = names.of(row.reporter_id.as_deref());
        more.own.iter_mut().for_each(|cell| told(cell, &names));
        row.more = Some(more);
    }
    Ok(())
}

pub fn fill_for(rows: &mut [IssueRow], fields: &[String]) -> Result<()> {
    let is_asked = |field: &str| fields.iter().any(|one| one == field);
    let is_needed = |field: &String| field.starts_with(OWN) || ASKED.contains(&field.as_str());
    if !fields.iter().any(is_needed) {
        return Ok(());
    }
    fill(rows)?;
    for more in rows.iter_mut().filter_map(|row| row.more.as_mut()) {
        more.own
            .retain(|cell| is_asked(&format!("{OWN}{}", cell.name)));
        if !is_asked("components") {
            more.components.clear();
        }
        if !is_asked("versions") {
            more.versions.clear();
        }
        more.sprint = more.sprint.take().filter(|_| is_asked("sprint"));
        more.reporter = more.reporter.take().filter(|_| is_asked("reporter"));
    }
    Ok(())
}
