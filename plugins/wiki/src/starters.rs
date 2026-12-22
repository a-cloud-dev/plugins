use acloud::prelude::*;
use acloud::serde_json::Value;

use crate::blocks::{child_pages, document, h, p};
use crate::builtins::plan;
use crate::document::blank;
use crate::language::pick;

#[data]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Starter {
    #[default]
    Blank,
    Team,
    Knowledge,
    Project,
}

pub struct StarterPage {
    pub title: String,
    pub emoji: String,
    pub doc: Value,
    pub child: bool,
}

fn home(de: bool, intro_de: &str, intro_en: &str) -> Value {
    document(vec![
        p(pick(de, intro_de, intro_en)),
        h(
            2,
            pick(de, "Seiten in diesem Bereich", "Pages in this space"),
        ),
        child_pages(pick(de, "Unterseiten", "Child pages")),
    ])
}

fn empty(title: &str, emoji: &str, child: bool) -> StarterPage {
    StarterPage {
        title: title.to_owned(),
        emoji: emoji.to_owned(),
        doc: blank(),
        child,
    }
}

pub fn starter_pages(starter: Starter, de: bool) -> Vec<StarterPage> {
    let root = |intro_de: &str, intro_en: &str| StarterPage {
        title: pick(de, "Startseite", "Home").to_owned(),
        emoji: "🏠".to_owned(),
        doc: home(de, intro_de, intro_en),
        child: false,
    };
    match starter {
        Starter::Blank => vec![root(
            "Willkommen. Bearbeite diese Seite oder leg neue Seiten an.",
            "Welcome. Edit this page or add new pages.",
        )],
        Starter::Team => vec![
            root(
                "Alles Wichtige für unser Team an einem Ort.",
                "Everything our team needs in one place.",
            ),
            empty(pick(de, "Besprechungsnotizen", "Meeting notes"), "📝", true),
            empty(pick(de, "Entscheidungen", "Decisions"), "⚖️", true),
            empty(pick(de, "Ziele", "Goals"), "🎯", true),
        ],
        Starter::Knowledge => vec![
            root(
                "Anleitungen und Wissen, das du schnell findest.",
                "Guides and knowledge you can find quickly.",
            ),
            empty(pick(de, "Erste Schritte", "Getting started"), "🚀", true),
            empty(pick(de, "Anleitungen", "How-to guides"), "📖", true),
            empty(pick(de, "Häufige Fragen", "FAQ"), "❓", true),
        ],
        Starter::Project => vec![
            root(
                "Plan, Anforderungen und Ergebnisse dieses Projekts.",
                "Plan, requirements and results of this project.",
            ),
            StarterPage {
                title: pick(de, "Projektplan", "Project plan").to_owned(),
                emoji: "🗓️".to_owned(),
                doc: document(plan(de)),
                child: true,
            },
            empty(pick(de, "Anforderungen", "Requirements"), "📐", true),
            empty(pick(de, "Besprechungen", "Meetings"), "📝", true),
        ],
    }
}
