use serde_json::{Value, json};

use super::model::SpaceStarter;
use super::templates_data::{document, h, p, pick, plan};
use super::text::blank_document;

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
        json!({"type": "childList"}),
    ])
}

fn empty(title: &str, emoji: &str, child: bool) -> StarterPage {
    StarterPage {
        title: title.to_owned(),
        emoji: emoji.to_owned(),
        doc: blank_document(),
        child,
    }
}

pub fn starter_pages(starter: SpaceStarter, locale: &str) -> Vec<StarterPage> {
    let de = locale.starts_with("de");
    let root = |intro_de: &str, intro_en: &str| StarterPage {
        title: pick(de, "Startseite", "Home").to_owned(),
        emoji: "🏠".to_owned(),
        doc: home(de, intro_de, intro_en),
        child: false,
    };
    match starter {
        SpaceStarter::Blank => vec![root(
            "Willkommen. Bearbeiten Sie diese Seite oder legen Sie neue Seiten an.",
            "Welcome. Edit this page or add new pages.",
        )],
        SpaceStarter::Team => vec![
            root(
                "Alles Wichtige für unser Team an einem Ort.",
                "Everything our team needs in one place.",
            ),
            empty(pick(de, "Besprechungsnotizen", "Meeting notes"), "📝", true),
            empty(pick(de, "Entscheidungen", "Decisions"), "⚖️", true),
            empty(pick(de, "Ziele", "Goals"), "🎯", true),
        ],
        SpaceStarter::Knowledge => vec![
            root(
                "Anleitungen und Wissen, das Sie schnell finden sollen.",
                "Guides and knowledge you can find quickly.",
            ),
            empty(pick(de, "Erste Schritte", "Getting started"), "🚀", true),
            empty(pick(de, "Anleitungen", "How-to guides"), "📖", true),
            empty(pick(de, "Häufige Fragen", "FAQ"), "❓", true),
        ],
        SpaceStarter::Project => vec![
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
