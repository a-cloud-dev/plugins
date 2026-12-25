use std::collections::HashMap;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::rows::IssueRow;
use crate::names::Names;

const LETTERS: usize = 200;

#[acloud::data]
#[derive(Clone)]
pub struct OwnCell {
    pub name: String,
    pub kind: String,
    pub value: Value,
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
    'own', (SELECT coalesce(jsonb_agg(jsonb_build_object('name', f."name", 'kind', f."kind", 'value', v."value") ORDER BY f."id"), '[]'::jsonb)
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

pub fn fill(rows: &mut [IssueRow]) -> Result<()> {
    if rows.is_empty() {
        return Ok(());
    }
    let ids: Vec<i64> = rows.iter().map(|row| row.id).collect();
    let found: Vec<(i64, Json<More>)> =
        acloud::db::statement(MORE).bind(Json(json!(ids))).rows()?;
    let mut held: HashMap<i64, More> = found
        .into_iter()
        .map(|(id, Json(more))| (id, more))
        .collect();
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
