use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use super::sheet::Sheet;
use super::{markdown, wiki};
use crate::fail;
use crate::issue::create::Draft;

const SECONDS: i64 = 60;
const LONGEST_TITLE: usize = 255;

pub fn priority_of(text: &str) -> Result<Option<i32>> {
    if ["", "none", "no priority"].contains(&text.to_lowercase().as_str()) {
        return Ok(None);
    }
    let word = match text.to_lowercase().as_str() {
        "lowest" | "trivial" => Some(1),
        "low" | "minor" => Some(2),
        "medium" => Some(3),
        "high" | "major" => Some(4),
        "highest" | "urgent" | "critical" | "blocker" => Some(5),
        other => other.parse().ok().filter(|n| (1..=5).contains(n)),
    };
    word.map(Some)
        .ok_or_else(|| fail::invalid("The priority is 1 to 5.", "Die Priorität ist 1 bis 5."))
}

pub fn paragraphs(text: &str) -> Option<Value> {
    if text.is_empty() {
        return None;
    }
    let lines: Vec<Value> = text
        .lines()
        .map(|line| match line.trim() {
            "" => json!({"type": "paragraph"}),
            words => json!({"type": "paragraph", "content": [{"type": "text", "text": words}]}),
        })
        .collect();
    Some(json!({"type": "doc", "content": lines}))
}

pub fn document(sheet: &Sheet, text: &str) -> Option<Value> {
    if sheet.is_jira() {
        return markdown::document(&wiki::as_markdown(text));
    }
    markdown::document(text)
}

fn description(sheet: &Sheet, row: usize) -> Option<Value> {
    let text = sheet.read(row, "description");
    match sheet.is_lenient() {
        true => document(sheet, text),
        false => paragraphs(text),
    }
}

pub fn is_cut(title: &str) -> bool {
    title.chars().count() > LONGEST_TITLE
}

fn cut(title: &str) -> String {
    match is_cut(title) {
        true => title.chars().take(LONGEST_TITLE - 1).chain(['…']).collect(),
        false => title.to_owned(),
    }
}

fn led(title: &str, text: Option<Value>) -> Option<Value> {
    let mut lead = paragraphs(title)?;
    let rest = text.and_then(|mut text| text["content"].as_array_mut().map(std::mem::take));
    if let Some(blocks) = lead["content"].as_array_mut() {
        blocks.extend(rest.unwrap_or_default());
    }
    Some(lead)
}

pub fn minutes(sheet: &Sheet, row: usize, name: &str) -> Option<i32> {
    let told: i64 = sheet.read(row, name).parse().ok()?;
    let minutes = match sheet.is_jira() {
        true => told / SECONDS,
        false => told,
    };
    i32::try_from(minutes).ok().filter(|minutes| *minutes >= 0)
}

pub fn points(sheet: &Sheet, row: usize) -> Result<Option<f64>> {
    let points = sheet.read(row, "points").replace(',', ".");
    (!points.is_empty())
        .then(|| points.parse())
        .transpose()
        .map_err(|_| fail::invalid("Points are a number.", "Punkte sind eine Zahl."))
}

pub fn of(sheet: &Sheet, row: usize, type_id: i64) -> Result<Draft> {
    let title = sheet.read(row, "summary");
    let text = description(sheet, row);
    Ok(Draft {
        type_id,
        summary: cut(title),
        description: if is_cut(title) {
            led(title, text)
        } else {
            text
        },
        labels: sheet.labels(row),
        points: points(sheet, row)?,
        original_estimate: minutes(sheet, row, "original").filter(|minutes| *minutes > 0),
        ..Draft::default()
    })
}
