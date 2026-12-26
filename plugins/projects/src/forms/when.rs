use std::collections::BTreeMap;

use acloud::prelude::*;
use acloud::serde_json::Value;

use super::{Question, When, own_field};
use crate::project::own_fields::has_options;
use crate::{fail, input, pairs};

fn is_choice(project: i64, field: &str) -> Result<bool> {
    if field == "priority" || field == "component" {
        return Ok(true);
    }
    let own = own_field(project, field)?;
    Ok(own.is_some_and(|one| has_options(&one.kind)))
}

pub fn checked(project: i64, question: &Question, before: &[Question]) -> Result<Option<When>> {
    let Some(when) = &question.when else {
        return Ok(None);
    };
    let is_before = before.iter().any(|one| one.field == when.field);
    if question.field == "summary" || !is_before || !is_choice(project, &when.field)? {
        return Err(fail::invalid(
            "A question can depend only on a choice asked before it.",
            "Eine Frage kann nur von einer Auswahl abhängen, die vor ihr kommt.",
        ));
    }
    Ok(Some(When {
        field: when.field.clone(),
        value: input::name(&when.value, 200)?,
    }))
}

fn is_chosen(answer: Option<&Value>, wanted: &str) -> bool {
    match answer {
        Some(Value::String(text)) => text == wanted || pairs::first(text) == wanted,
        Some(Value::Number(number)) => number.to_string() == wanted,
        Some(Value::Array(all)) => all.iter().any(|one| one.as_str() == Some(wanted)),
        _ => false,
    }
}

pub fn alive(project: i64, questions: Vec<Question>) -> Result<Vec<Question>> {
    let mut kept: Vec<Question> = Vec::new();
    for mut question in questions {
        if question.field.starts_with("own:") && own_field(project, &question.field)?.is_none() {
            continue;
        }
        let is_held = |when: &When| kept.iter().any(|one| one.field == when.field);
        question.when = question.when.filter(is_held);
        kept.push(question);
    }
    Ok(kept)
}

pub fn shown(questions: Vec<Question>, answers: &BTreeMap<String, Value>) -> Vec<Question> {
    let mut shown: Vec<Question> = Vec::new();
    for question in questions {
        let is_met = question.when.as_ref().is_none_or(|when| {
            shown.iter().any(|one| one.field == when.field)
                && is_chosen(answers.get(&when.field), &when.value)
        });
        if is_met {
            shown.push(question);
        }
    }
    shown
}
