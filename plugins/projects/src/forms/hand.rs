use std::collections::BTreeMap;

use acloud::blobs::Blob;
use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::{Question, is_empty, own_field};
use crate::access::{self, Level};
use crate::issue::create::{self, Draft};
use crate::issue::{attach, fields, watch};
use crate::project::config;
use crate::tables::{Component, Form, FormEntry, NewFormEntry, Project};
use crate::{dates, fail, input};

const MOST_LETTERS: usize = 10_000;
const ENTRIES_SHOWN: i64 = 20;
const MOST_FILES: usize = 10;

#[acloud::data]
pub struct Choice {
    pub id: i64,
    pub name: String,
}

#[acloud::data]
pub struct Entry {
    pub key: String,
    pub summary: String,
    pub at: i64,
    pub status: String,
    pub category: String,
}

#[acloud::data]
pub struct Asked {
    pub id: i64,
    pub name: String,
    pub intro: String,
    pub project: String,
    pub questions: Vec<Question>,
    pub fields: Vec<config::FieldView>,
    pub components: Vec<Choice>,
    pub entries: Vec<Entry>,
    pub open: bool,
    pub inside: bool,
}

fn reached(id: i64) -> Result<(Form, Project, bool)> {
    let form = Form::find(Id::from(id))?.ok_or_else(fail::not_found)?;
    let level = access::level(form.project_id)?;
    let is_admin = level == Some(Level::Admin);
    if (level.is_none() && !form.everyone) || (!form.open && !is_admin) {
        return Err(fail::not_found());
    }
    let project = Project::get(Id::from(form.project_id))?;
    Ok((form, project, level.is_some()))
}

const ENTRIES: &str = r#"SELECT CASE WHEN p."id" = f."project_id" THEN concat(p."key", '-', i."number") ELSE '' END, e."summary", e."at", s."name", s."category"
  FROM "form_entry" e JOIN "form" f ON f."id" = e."form_id" JOIN "issue" i ON i."id" = e."issue_id"
  JOIN "project" p ON p."id" = i."project_id" JOIN "status" s ON s."id" = i."status_id"
  WHERE e."form_id" = $1 AND e."user_id" = $2 ORDER BY e."id" DESC LIMIT $3"#;

fn entries(form: i64) -> Result<Vec<Entry>> {
    let found: Vec<(String, String, i64, String, String)> = acloud::db::statement(ENTRIES)
        .bind(form)
        .bind(access::person())
        .bind(ENTRIES_SHOWN)
        .rows()?;
    Ok(found
        .into_iter()
        .map(|(key, summary, at, status, category)| Entry {
            key,
            summary,
            at,
            status,
            category,
        })
        .collect())
}

pub fn asked(id: i64) -> Result<Asked> {
    let (form, project, inside) = reached(id)?;
    let mut questions = Vec::new();
    let mut fields = Vec::new();
    for question in form.questions.0 {
        if let Some(field) = own_field(form.project_id, &question.field)? {
            fields.push(config::FieldView {
                id: field.id.get(),
                name: field.name,
                kind: field.kind,
                options: json!(field.options.0),
            });
        } else if question.field.starts_with("own:") {
            continue;
        }
        questions.push(question);
    }
    let components = match questions.iter().any(|one| one.field == "component") {
        true => Component::query()
            .filter(Component::PROJECT_ID.eq(form.project_id))
            .order_by("name")
            .all()?,
        false => Vec::new(),
    };
    Ok(Asked {
        id,
        name: form.name,
        intro: form.intro,
        project: project.name,
        questions,
        fields,
        components: components
            .into_iter()
            .map(|one| Choice {
                id: one.id.get(),
                name: one.name,
            })
            .collect(),
        entries: entries(id)?,
        open: form.open && project.archived_at.is_none(),
        inside,
    })
}

fn document(text: &str) -> Value {
    let paragraph = |line: &str| match line.trim_end() {
        "" => json!({"type": "paragraph"}),
        line => json!({"type": "paragraph", "content": [{"type": "text", "text": line}]}),
    };
    let lines: Vec<Value> = text.trim().lines().map(paragraph).collect();
    json!({"type": "doc", "content": lines})
}

fn unfit() -> acloud::Error {
    fail::invalid("This answer does not fit.", "Diese Antwort passt nicht.")
}

fn answered(draft: &mut Draft, field: &str, value: &Value) -> Result<()> {
    let text = || value.as_str().map(str::to_owned).ok_or_else(unfit);
    let number = || value.as_i64().ok_or_else(unfit);
    match field {
        "summary" => draft.summary = text()?,
        "description" => {
            let text = input::short(&text()?, MOST_LETTERS)?;
            draft.description = Some(document(&text));
        }
        "priority" => {
            draft.priority = Some(i32::try_from(number()?).map_err(|_| unfit())?);
        }
        "dueDate" => draft.due_date = Some(text()?),
        "component" => draft.component_ids = vec![number()?],
        own => {
            let id = own.trim_start_matches("own:").to_owned();
            draft.values.insert(id, Some(value.clone()));
        }
    }
    Ok(())
}

fn kind_of(form: &Form) -> Result<i64> {
    let types = config::types(form.project_id)?;
    let kept = types.iter().find(|one| one.id.get() == form.type_id);
    let usual = || types.iter().find(|one| one.level == 1);
    let none = || fail::invalid("Unknown type.", "Unbekannter Typ.");
    let found = kept.or_else(usual).ok_or_else(none)?;
    Ok(found.id.get())
}

fn files_for(form: &Form, sent: Vec<Blob>) -> Result<Vec<Blob>> {
    let Some(question) = form.questions.0.iter().find(|one| one.field == "files") else {
        return Ok(Vec::new());
    };
    if sent.len() > MOST_FILES {
        return Err(fail::invalid(
            "Send at most 10 files.",
            "Bitte höchstens 10 Dateien senden.",
        ));
    }
    if question.needed && sent.is_empty() {
        return Err(unanswered());
    }
    Ok(sent)
}

fn unanswered() -> acloud::Error {
    fail::invalid(
        "Answer every required question.",
        "Bitte alle Pflichtfragen beantworten.",
    )
}

pub fn hand_in(id: i64, answers: &BTreeMap<String, Value>, sent: Vec<Blob>) -> Result<()> {
    let (form, project, inside) = reached(id)?;
    if !form.open || project.archived_at.is_some() {
        return Err(fail::invalid(
            "This form is closed.",
            "Dieses Formular ist geschlossen.",
        ));
    }
    let mut draft = Draft {
        type_id: kind_of(&form)?,
        ..Draft::default()
    };
    let files = files_for(&form, sent)?;
    let asked = form.questions.0.iter().filter(|one| one.field != "files");
    for question in asked {
        let is_gone = question.field.starts_with("own:")
            && own_field(form.project_id, &question.field)?.is_none();
        let answer = answers.get(&question.field);
        match answer.filter(|answer| !is_empty(Some(answer))) {
            Some(answer) if !is_gone => answered(&mut draft, &question.field, answer)?,
            None if question.needed && !is_gone => {
                return Err(unanswered());
            }
            _ => {}
        }
    }
    let mut draft = create::begun(&project, &draft)?;
    draft.labels.extend(form.label.clone());
    draft.labels = fields::labels(&draft.labels)?;
    let issue = create::insert(&project, &draft)?;
    attach::stored(issue.id.get(), files)?;
    let person = access::person();
    if !inside {
        watch::drop(issue.id.get(), &person)?;
    }
    FormEntry::insert(NewFormEntry {
        form_id: id,
        issue_id: issue.id.get(),
        user_id: person,
        summary: issue.summary,
        at: dates::now(),
    })?;
    Ok(())
}
