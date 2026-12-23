use acloud::prelude::*;
use acloud::serde_json::{Value, json};

use crate::blocks::{child_pages, document};
use crate::document::{children, text_of};
use crate::language::pick;
use crate::reader;

pub struct Builtin {
    pub id: &'static str,
    pub group: &'static str,
    pub emoji: &'static str,
    pub title: (&'static str, &'static str),
    pub description: (&'static str, &'static str),
    text: (&'static str, &'static str),
}

macro_rules! builtin {
    ($id:literal, $group:literal, $emoji:literal, $title:expr, $description:expr) => {
        Builtin {
            id: $id,
            group: $group,
            emoji: $emoji,
            title: $title,
            description: $description,
            text: (
                include_str!(concat!("templates/de/", $id, ".md")),
                include_str!(concat!("templates/en/", $id, ".md")),
            ),
        }
    };
}

pub const BUILTINS: [Builtin; 12] = [
    builtin!(
        "meeting",
        "meetings",
        "📝",
        ("Besprechung", "Meeting notes"),
        (
            "Themen, Entscheidungen und wer was tut",
            "Agenda, decisions and who does what"
        )
    ),
    builtin!(
        "decision",
        "decisions",
        "⚖️",
        ("Entscheidung", "Decision"),
        (
            "Möglichkeiten abwägen und festhalten, warum",
            "Weigh the options and record why"
        )
    ),
    builtin!(
        "howto",
        "guides",
        "📖",
        ("Anleitung", "How-to guide"),
        (
            "Schritt für Schritt, mit Hilfe bei Problemen",
            "Step by step, with help when it fails"
        )
    ),
    builtin!(
        "plan",
        "planning",
        "🗓️",
        ("Projektplan", "Project plan"),
        (
            "Ziel, Beteiligte, Meilensteine und Risiken",
            "Goal, people, milestones and risks"
        )
    ),
    builtin!(
        "weekly",
        "meetings",
        "📬",
        ("Wochenbericht", "Weekly report"),
        (
            "Erledigt, geplant und was im Weg steht",
            "Done, planned and what is in the way"
        )
    ),
    builtin!(
        "one-to-one",
        "meetings",
        "💬",
        ("Gespräch zu zweit", "One-to-one"),
        (
            "Themen von beiden, Rückmeldung, Vereinbartes",
            "Topics of both, feedback, agreements"
        )
    ),
    builtin!(
        "retrospective",
        "decisions",
        "🔁",
        ("Rückblick", "Retrospective"),
        (
            "Was gut lief, was schwierig war, was wir ändern",
            "What went well, what was hard, what we change"
        )
    ),
    builtin!(
        "requirements",
        "planning",
        "📐",
        ("Anforderungen", "Requirements"),
        (
            "Problem, Ziele, was gebaut wird und was nicht",
            "Problem, goals, what is built and what is not"
        )
    ),
    builtin!(
        "goals",
        "planning",
        "🎯",
        ("Ziele", "Goals"),
        (
            "Woran wir messen, dass es besser wird",
            "How we measure that things get better"
        )
    ),
    builtin!(
        "incident",
        "decisions",
        "🚨",
        ("Störung", "Incident"),
        (
            "Verlauf, Ursache und was sich ändern muss",
            "Timeline, cause and what has to change"
        )
    ),
    builtin!(
        "onboarding",
        "guides",
        "👋",
        ("Einarbeitung", "Onboarding"),
        (
            "Die ersten Tage und Wochen zum Abhaken",
            "The first days and weeks to tick off"
        )
    ),
    builtin!(
        "handover",
        "guides",
        "🤝",
        ("Übergabe", "Handover"),
        (
            "Was läuft, was wiederkommt, wen man kennen muss",
            "What is running, what recurs, who to know"
        )
    ),
];

impl Builtin {
    pub fn doc(&self, german: bool) -> Value {
        let today = Timestamp::now().to_string();
        let day = today.get(..10).unwrap_or_default();
        let mut blocks = reader::read(pick(german, self.text.0, self.text.1));
        for block in &mut blocks {
            finish(block, day, german);
        }
        document(blocks)
    }
}

pub fn plan(german: bool) -> Value {
    let found = BUILTINS.iter().find(|one| one.id == "plan");
    found.map_or_else(crate::document::blank, |one| one.doc(german))
}

fn finish(node: &mut Value, day: &str, german: bool) {
    match text_of(node).as_str() {
        "{toc}" => *node = json!({"type": "toc", "attrs": {"items": []}}),
        "{children}" => *node = child_pages(pick(german, "Unterseiten", "Child pages")),
        _ => {}
    }
    if node["type"] == "table" {
        drop_empty_head(node);
    }
    let Some(content) = node.get_mut("content").and_then(Value::as_array_mut) else {
        return;
    };
    let mut finished = Vec::with_capacity(content.len());
    for mut child in content.drain(..) {
        match child["text"].as_str() {
            Some(text) if text.contains('{') => finished.extend(marked(text, day)),
            _ => {
                finish(&mut child, day, german);
                finished.push(child);
            }
        }
    }
    *content = finished;
}

fn drop_empty_head(table: &mut Value) {
    let is_empty = children(table)
        .first()
        .is_some_and(|row| text_of(row).is_empty());
    if let Some(rows) = table["content"].as_array_mut()
        && is_empty
    {
        rows.remove(0);
    }
}

fn marked(text: &str, day: &str) -> Vec<Value> {
    text.split_inclusive('}')
        .flat_map(|part| {
            let (before, token) = part.split_once('{').unwrap_or((part, ""));
            let plain = (!before.is_empty()).then(|| json!({"type": "text", "text": before}));
            [plain, token_of(token.trim_end_matches('}'), day)]
        })
        .flatten()
        .collect()
}

fn token_of(token: &str, day: &str) -> Option<Value> {
    if token == "date" {
        return Some(json!({"type": "due", "attrs": {"date": day}}));
    }
    let (color, text) = token.strip_prefix("status:")?.split_once(':')?;
    Some(json!({"type": "status", "attrs": {"text": text, "color": color}}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_template_is_whole_in_both_languages() {
        for one in &BUILTINS {
            let shapes = [true, false].map(|german| {
                let doc = one.doc(german);
                assert_eq!(crate::shape::fault(&doc), None, "{}", one.id);
                assert!(!text_of(&doc).contains('{'), "{} keeps a mark", one.id);
                let kinds = children(&doc).iter().map(|block| block["type"].to_string());
                kinds.collect::<Vec<_>>()
            });
            assert_eq!(shapes[0], shapes[1], "{} differs", one.id);
            assert!(shapes[0].len() > 6, "{} is too short", one.id);
        }
    }

    #[test]
    fn marks_in_a_template_become_a_date_and_a_state() {
        let found = marked("{date} {status:green:Fine}", "2026-12-23");
        assert_eq!(found[0]["attrs"]["date"], "2026-12-23");
        assert_eq!(found[1]["text"], " ");
        assert_eq!(found[2]["attrs"]["text"], "Fine");
    }
}
