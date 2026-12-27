use acloud::prelude::*;
use regex_lite::{Regex, RegexBuilder};

use super::sharing::parts::{self, Pairs};
use crate::tables::{CustomField, Issue, IssueValue};
use crate::{fail, input};

const OWN: &str = "field:";
const KINDS: [&str; 3] = ["text", "paragraph", "url"];
const MOST: usize = 5;
const LETTERS: usize = 500;
const COMPILED_BYTES: usize = 1 << 18;

#[acloud::data]
#[derive(Clone)]
pub struct Shape {
    pub field: String,
    pub pattern: String,
}

fn read(pattern: &str) -> Result<Regex> {
    let mut builder = RegexBuilder::new(pattern);
    builder.size_limit(COMPILED_BYTES).build().map_err(|_| {
        fail::invalid(
            &format!("This pattern cannot be read: {pattern}"),
            &format!("Dieses Muster ist nicht lesbar: {pattern}"),
        )
    })
}

fn own(project: i64, field: &str) -> Result<Option<CustomField>> {
    let Some(id) = field
        .strip_prefix(OWN)
        .and_then(|id| id.parse::<i64>().ok())
    else {
        return Ok(None);
    };
    let found = CustomField::find(Id::from(id))?;
    Ok(found.filter(|f| f.project_id == project && KINDS.contains(&f.kind.as_str())))
}

fn is_known(project: i64, field: &str) -> Result<bool> {
    Ok(matches!(field, "summary" | "description") || own(project, field)?.is_some())
}

pub fn checked(project: i64, shapes: Vec<Shape>) -> Result<Vec<Shape>> {
    if shapes.len() > MOST {
        return Err(fail::invalid(
            "A step has at most 5 patterns.",
            "Ein Schritt hat höchstens 5 Muster.",
        ));
    }
    let mut kept = Vec::new();
    for shape in shapes {
        let pattern = input::name(&shape.pattern, LETTERS)?;
        read(&pattern)?;
        if !is_known(project, &shape.field)? {
            return Err(fail::not_found());
        }
        let field = shape.field;
        kept.push(Shape { field, pattern });
    }
    Ok(kept)
}

pub fn possible(project: i64, shapes: Vec<Shape>) -> Result<Vec<Shape>> {
    let mut kept = Vec::new();
    for shape in shapes {
        if is_known(project, &shape.field)? {
            kept.push(shape);
        }
    }
    Ok(kept)
}

pub fn translated(shapes: Vec<Shape>, fields: &Pairs) -> Vec<Shape> {
    let own = |shape: Shape| {
        let name = parts::translated(&[shape.field], fields).pop()?;
        let pattern = shape.pattern;
        Some(Shape {
            field: name,
            pattern,
        })
    };
    shapes.into_iter().filter_map(own).collect()
}

fn value(issue: &Issue, field: i64) -> Result<String> {
    let held = IssueValue::query()
        .filter(IssueValue::ISSUE_ID.eq(issue.id.get()))
        .filter(IssueValue::FIELD_ID.eq(field))
        .first()?;
    let text = held.and_then(|held| held.value.0.as_str().map(str::to_owned));
    Ok(text.unwrap_or_default())
}

fn written(issue: &Issue, field: &str) -> Result<Option<(String, String, String)>> {
    let named = |english: &str, german: &str, text: &str| {
        Some((english.to_owned(), german.to_owned(), text.to_owned()))
    };
    Ok(match field {
        "summary" => named("Summary", "Zusammenfassung", &issue.summary),
        "description" => named("Description", "Beschreibung", &issue.description_text),
        field => match own(issue.project_id, field)? {
            Some(own) => named(&own.name, &own.name, &value(issue, own.id.get())?),
            None => None,
        },
    })
}

pub fn demand(issue: &Issue, shapes: &[Shape], told: &str) -> Result<()> {
    for Shape { field, pattern } in shapes {
        let Some((english, german, text)) = written(issue, field)? else {
            continue;
        };
        if read(pattern)?.is_match(&text) {
            continue;
        }
        return Err(match told {
            "" => fail::invalid(
                &format!("{english} has to follow the pattern {pattern}"),
                &format!("{german} muss dem Muster {pattern} folgen"),
            ),
            told => fail::invalid(told, told),
        });
    }
    Ok(())
}
