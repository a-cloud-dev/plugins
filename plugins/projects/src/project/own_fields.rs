use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::{Map, Value, json};

use super::change::{Renamed, owned, taken};
use super::passing;
use crate::rules;
use crate::tables::{CustomField, Form, IssueType, NewCustomField};
use crate::{fail, input};

const KINDS: [&str; 10] = [
    "text",
    "paragraph",
    "number",
    "date",
    "moment",
    "select",
    "multiselect",
    "user",
    "people",
    "url",
];
const MOST_OPTIONS: usize = 100;
const OPTION_LETTERS: usize = 200;

const EMPTIED: &str = r#"DELETE FROM "issue_value"
  WHERE "field_id" = $1 AND "value" = '[]'::jsonb"#;

const DROPPED: &str = r#"DELETE FROM "issue_value" WHERE "field_id" = $1
  AND left(cast("value" AS text), 1) = '"' AND cast($2 AS jsonb) -> ("value" #>> '{}') = 'null'::jsonb"#;

const RENAMED: &str = r#"UPDATE "issue_value" SET "value" = cast($2 AS jsonb) -> ("value" #>> '{}')
  WHERE "field_id" = $1 AND left(cast("value" AS text), 1) = '"'
    AND cast($2 AS jsonb) -> ("value" #>> '{}') IS NOT NULL"#;

const RELISTED: &str = r#"UPDATE "issue_value" SET "value" = (
    SELECT coalesce(jsonb_agg(coalesce(cast($2 AS jsonb) -> o."name", to_jsonb(o."name")) ORDER BY o."at"), '[]'::jsonb)
    FROM jsonb_array_elements_text(CASE left(cast("value" AS text), 1) WHEN '[' THEN "value" ELSE '[]'::jsonb END)
      WITH ORDINALITY AS o("name", "at")
    WHERE cast($2 AS jsonb) -> o."name" IS DISTINCT FROM 'null'::jsonb)
  WHERE "field_id" = $1 AND left(cast("value" AS text), 1) = '['"#;

fn has_options(kind: &str) -> bool {
    kind == "select" || kind == "multiselect"
}

fn listed(kind: &str, options: &[String]) -> Result<Vec<String>> {
    let mut kept: Vec<String> = Vec::new();
    for option in options {
        let option = input::name(option, OPTION_LETTERS)?;
        if !kept.contains(&option) {
            kept.push(option);
        }
    }
    if has_options(kind) && kept.is_empty() || kept.len() > MOST_OPTIONS {
        return Err(fail::invalid(
            "A choice has 1 to 100 options.",
            "Eine Auswahl hat 1 bis 100 Optionen.",
        ));
    }
    Ok(kept)
}

pub fn add(project: i64, name: &str, kind: &str, options: &[String]) -> Result<()> {
    if !KINDS.contains(&kind) {
        return Err(fail::invalid(
            "Choose a known field kind.",
            "Bitte eine bekannte Feldart wählen.",
        ));
    }
    taken(CustomField::insert(NewCustomField {
        project_id: project,
        name: input::name(name, 60)?,
        kind: kind.to_owned(),
        options: Json(listed(kind, options)?),
        origin_id: None,
    }))?;
    Ok(())
}

fn became(before: &[String], options: &[Renamed]) -> Map<String, Value> {
    let mut changed = Map::new();
    for old in before {
        let now = options
            .iter()
            .find(|option| option.was.as_ref() == Some(old));
        let now = now.map(|option| option.name.trim());
        if now != Some(old.as_str()) {
            changed.insert(old.clone(), json!(now));
        }
    }
    changed
}

pub fn renewed(value: &Value, changed: &Map<String, Value>) -> Value {
    match value {
        Value::Array(all) => {
            let kept = all.iter().map(|one| renewed(one, changed));
            let kept: Vec<Value> = kept.filter(|one| !one.is_null()).collect();
            match kept.is_empty() {
                true => Value::Null,
                false => Value::Array(kept),
            }
        }
        Value::String(text) => changed.get(text).unwrap_or(value).clone(),
        other => other.clone(),
    }
}

fn values(field: i64, changed: &Map<String, Value>) -> Result<()> {
    for text in [DROPPED, RENAMED, RELISTED] {
        acloud::db::statement(text)
            .bind(field)
            .bind(Json(Value::Object(changed.clone())))
            .execute()?;
    }
    acloud::db::statement(EMPTIED)
        .bind(field)
        .execute()
        .map(drop)
}

fn starts(project: i64, field: i64, changed: &Map<String, Value>) -> Result<()> {
    let id = field.to_string();
    for mut kind in IssueType::query()
        .filter(IssueType::PROJECT_ID.eq(project))
        .all()?
    {
        let Some(Json(layout)) = &mut kind.layout else {
            continue;
        };
        let Some(value) = layout.start.values.get_mut(&id) else {
            continue;
        };
        *value = renewed(value, changed);
        if value.is_null() {
            layout.start.values.remove(&id);
        }
        kind.update()?;
    }
    Ok(())
}

fn questions(project: i64, field: i64, changed: &Map<String, Value>) -> Result<()> {
    let own = format!("own:{field}");
    for mut form in Form::query().filter(Form::PROJECT_ID.eq(project)).all()? {
        let mut is_changed = false;
        for question in &mut form.questions.0 {
            let when = question.when.as_mut().filter(|when| when.field == own);
            if let Some((when, Value::String(new))) =
                when.and_then(|when| changed.get(&when.value).map(|new| (when, new)))
            {
                when.value.clone_from(new);
                is_changed = true;
            }
        }
        if is_changed {
            form.update()?;
        }
    }
    Ok(())
}

pub fn edit(project: i64, id: i64, name: &str, options: &[Renamed]) -> Result<()> {
    let found = CustomField::find(Id::from(id))?.filter(|f| f.project_id == project);
    let mut field = owned(found)?;
    if has_options(&field.kind) {
        let wanted: Vec<String> = options.iter().map(|option| option.name.clone()).collect();
        let wanted = listed(&field.kind, &wanted)?;
        let changed = became(&field.options.0, options);
        if !changed.is_empty() {
            let mut holders = CustomField::query()
                .filter(CustomField::ORIGIN_ID.eq(id))
                .all()?;
            holders.push(CustomField::get(field.id)?);
            for holder in holders {
                let (home, id) = (holder.project_id, holder.id.get());
                values(id, &changed)?;
                starts(home, id, &changed)?;
                questions(home, id, &changed)?;
                rules::revalue(home, id, &changed)?;
            }
        }
        field.options = Json(wanted);
    }
    field.name = input::name(name, 60)?;
    taken(field.update())?;
    passing::settle(project)
}
