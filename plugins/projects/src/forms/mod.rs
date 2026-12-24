mod hand;
mod when;

use acloud::http::Json;
use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::access::{self, Level, Visible};
use crate::issue::fields;
use crate::tables::{CustomField, Form, FormEntry, NewForm};
use crate::{fail, input};

pub use hand::{Asked, asked, hand_in};

const MOST_FORMS: i64 = 50;
const MOST_QUESTIONS: usize = 30;
const PLAIN: [&str; 6] = [
    "summary",
    "description",
    "priority",
    "dueDate",
    "component",
    "files",
];

#[acloud::data]
#[derive(Clone)]
pub struct Question {
    pub field: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub needed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<When>,
}

#[acloud::data]
#[derive(Clone)]
pub struct When {
    pub field: String,
    pub value: String,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct FormInput {
    pub name: String,
    #[serde(default)]
    pub intro: String,
    pub type_id: i64,
    pub questions: Vec<Question>,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub everyone: bool,
    #[serde(default)]
    pub open: bool,
}

#[acloud::data]
#[serde(rename_all = "camelCase")]
pub struct FormView {
    pub id: i64,
    pub name: String,
    pub intro: String,
    pub type_id: i64,
    pub questions: Vec<Question>,
    pub label: String,
    pub everyone: bool,
    pub open: bool,
    pub entries: i64,
}

#[acloud::data]
pub struct Offered {
    pub id: i64,
    pub name: String,
    pub project: String,
    pub color: String,
}

fn view(form: Form, entries: i64) -> FormView {
    FormView {
        id: form.id.get(),
        name: form.name,
        intro: form.intro,
        type_id: form.type_id,
        questions: form.questions.0,
        label: form.label.unwrap_or_default(),
        everyone: form.everyone,
        open: form.open,
        entries,
    }
}

const COUNTS: &str = r#"SELECT f."id", count(e."id") FROM "form" f
  LEFT JOIN "form_entry" e ON e."form_id" = f."id" WHERE f."project_id" = $1 GROUP BY f."id""#;

pub fn list(project: i64) -> Result<Vec<FormView>> {
    access::require(project, Level::Admin)?;
    let counts: Vec<(i64, i64)> = acloud::db::statement(COUNTS).bind(project).rows()?;
    let of = |id: i64| counts.iter().find(|(form, _)| *form == id);
    Ok(Form::query()
        .filter(Form::PROJECT_ID.eq(project))
        .order_by("id")
        .all()?
        .into_iter()
        .map(|form| {
            let entries = of(form.id.get()).map_or(0, |(_, count)| *count);
            view(form, entries)
        })
        .collect())
}

const OFFERED: &str = r#"SELECT f."id", f."name", p."name", p."color" FROM "form" f
  JOIN "project" p ON p."id" = f."project_id"
  WHERE f."open" AND p."archived_at" IS NULL AND (f."everyone"
    OR f."project_id" = ANY(cast(replace(replace(cast($1 AS text), '[', '{'), ']', '}') AS bigint[])))
    AND ($2 = '' OR position(lower($2) IN lower(concat(f."name", ' ', p."name"))) > 0)
  ORDER BY lower(p."name"), lower(f."name"), f."id" LIMIT 100"#;

pub fn offered(text: &str) -> Result<Vec<Offered>> {
    let found: Vec<(i64, String, String, String)> = acloud::db::statement(OFFERED)
        .bind(Visible::load()?.parameter())
        .bind(text.trim().to_owned())
        .rows()?;
    Ok(found
        .into_iter()
        .map(|(id, name, project, color)| Offered {
            id,
            name,
            project,
            color,
        })
        .collect())
}

fn own_field(project: i64, field: &str) -> Result<Option<CustomField>> {
    let Some(id) = field
        .strip_prefix("own:")
        .and_then(|id| id.parse::<i64>().ok())
    else {
        return Ok(None);
    };
    let found = CustomField::find(Id::from(id))?;
    Ok(found.filter(|one| {
        one.project_id == project && !["user", "people"].contains(&one.kind.as_str())
    }))
}

fn questions(project: i64, wanted: &[Question]) -> Result<Vec<Question>> {
    let unknown = || {
        fail::invalid(
            "A form cannot ask for this field.",
            "Ein Formular kann dieses Feld nicht abfragen.",
        )
    };
    let mut kept: Vec<Question> = Vec::new();
    for question in wanted {
        let is_known = PLAIN.contains(&question.field.as_str())
            || own_field(project, &question.field)?.is_some();
        if !is_known || kept.iter().any(|one| one.field == question.field) {
            return Err(unknown());
        }
        kept.push(Question {
            field: question.field.clone(),
            title: input::short(question.title.trim(), 200)?,
            needed: question.needed || question.field == "summary",
            when: when::checked(project, question, &kept)?,
        });
    }
    if kept.len() > MOST_QUESTIONS || kept.iter().all(|one| one.field != "summary") {
        return Err(fail::invalid(
            "A form asks for a summary and at most 29 more fields.",
            "Ein Formular fragt nach einer Zusammenfassung und höchstens 29 weiteren Feldern.",
        ));
    }
    Ok(kept)
}

fn checked(project: i64, input: &FormInput) -> Result<NewForm> {
    let kind = fields::kind(project, input.type_id)?;
    if kind.level > 1 {
        return Err(fail::invalid(
            "A form cannot create subtasks.",
            "Ein Formular kann keine Untervorgänge anlegen.",
        ));
    }
    let labels = match input.label.trim() {
        "" => Vec::new(),
        label => fields::labels(&[label.to_owned()])?,
    };
    Ok(NewForm {
        project_id: project,
        name: input::name(&input.name, 100)?,
        intro: input::short(input.intro.trim(), 2000)?,
        type_id: input.type_id,
        questions: Json(questions(project, &input.questions)?),
        label: labels.into_iter().next(),
        everyone: input.everyone,
        open: input.open,
    })
}

pub fn add(project: i64, input: &FormInput) -> Result<FormView> {
    access::require(project, Level::Admin)?;
    let count = Form::query().filter(Form::PROJECT_ID.eq(project)).count()?;
    if count >= MOST_FORMS {
        return Err(fail::invalid(
            "A project holds at most 50 forms.",
            "Ein Projekt hat höchstens 50 Formulare.",
        ));
    }
    Ok(view(Form::insert(checked(project, input)?)?, 0))
}

fn owned(id: i64) -> Result<Form> {
    let form = Form::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    access::require(form.project_id, Level::Admin)?;
    Ok(form)
}

pub fn change(id: i64, input: &FormInput) -> Result<FormView> {
    let mut form = owned(id)?;
    let new = checked(form.project_id, input)?;
    form.name = new.name;
    form.intro = new.intro;
    form.type_id = new.type_id;
    form.questions = new.questions;
    form.label = new.label;
    form.everyone = new.everyone;
    form.open = new.open;
    form.update()?;
    let entries = FormEntry::query()
        .filter(FormEntry::FORM_ID.eq(id))
        .count()?;
    Ok(view(form, entries))
}

pub fn remove(id: i64) -> Result<()> {
    Form::delete(owned(id)?.id)
}

fn is_empty(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null) => true,
        Some(Value::String(text)) => text.trim().is_empty(),
        Some(Value::Array(all)) => all.is_empty(),
        Some(_) => false,
    }
}
