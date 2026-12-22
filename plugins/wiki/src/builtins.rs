use acloud::serde_json::{Value, json};

use crate::blocks::{bullets, child_pages, h, numbered, p, panel, status, table, todos};
use crate::language::pick;

pub struct Builtin {
    pub id: &'static str,
    pub emoji: &'static str,
    pub title: (&'static str, &'static str),
    pub description: (&'static str, &'static str),
    pub build: fn(bool) -> Vec<Value>,
}

fn meeting(de: bool) -> Vec<Value> {
    let mut out = vec![
        panel(
            "info",
            pick(
                de,
                "Datum, Ort und Teilnehmende eintragen.",
                "Add the date, place and attendees.",
            ),
        ),
        h(2, pick(de, "Teilnehmende", "Attendees")),
        p(pick(de, "@Namen hier erwähnen", "Mention people here")),
        h(2, pick(de, "Agenda", "Agenda")),
    ];
    out.extend(numbered(&[
        pick(de, "Punkt 1", "Item 1"),
        pick(de, "Punkt 2", "Item 2"),
    ]));
    out.push(h(2, pick(de, "Notizen", "Notes")));
    out.push(p(""));
    out.push(h(2, pick(de, "Aufgaben", "Action items")));
    out.extend(todos(&[pick(
        de,
        "Aufgabe, Verantwortliche, Termin",
        "Task, owner, due date",
    )]));
    out
}

fn decision(de: bool) -> Vec<Value> {
    vec![
        table(&[
            &[pick(de, "Feld", "Field"), pick(de, "Inhalt", "Details")],
            &[pick(de, "Status", "Status"), pick(de, "Offen", "Open")],
            &[pick(de, "Entscheidende", "Deciders"), ""],
            &[pick(de, "Datum", "Date"), ""],
        ]),
        h(2, pick(de, "Hintergrund", "Context")),
        p(pick(
            de,
            "Worum geht es und warum muss entschieden werden?",
            "What is this about and why does it need a decision?",
        )),
        h(2, pick(de, "Optionen", "Options")),
        table(&[
            &[
                pick(de, "Option", "Option"),
                pick(de, "Vorteile", "Pros"),
                pick(de, "Nachteile", "Cons"),
            ],
            &["A", "", ""],
            &["B", "", ""],
        ]),
        h(2, pick(de, "Entscheidung", "Decision")),
        p(pick(
            de,
            "Welche Option wurde gewählt und warum?",
            "Which option was chosen and why?",
        )),
        h(2, pick(de, "Folgen", "Consequences")),
        p(""),
    ]
}

fn howto(de: bool) -> Vec<Value> {
    let mut out = vec![
        panel(
            "info",
            pick(
                de,
                "Wofür ist diese Anleitung und für wen?",
                "What is this guide for and who is it for?",
            ),
        ),
        json!({"type": "toc", "attrs": {"items": []}}),
        h(2, pick(de, "Voraussetzungen", "Prerequisites")),
    ];
    out.extend(bullets(&[pick(de, "Voraussetzung", "Requirement")]));
    out.push(h(2, pick(de, "Schritte", "Steps")));
    out.extend(numbered(&[
        pick(de, "Erster Schritt", "First step"),
        pick(de, "Zweiter Schritt", "Second step"),
    ]));
    out.push(h(2, pick(de, "Fehlerbehebung", "Troubleshooting")));
    out.push(panel(
        "warning",
        pick(
            de,
            "Häufige Probleme und ihre Lösung.",
            "Common problems and how to solve them.",
        ),
    ));
    out
}

fn requirements(de: bool) -> Vec<Value> {
    let mut out = vec![
        table(&[
            &[pick(de, "Feld", "Field"), pick(de, "Inhalt", "Details")],
            &[pick(de, "Verantwortlich", "Owner"), ""],
            &[pick(de, "Ziel-Release", "Target release"), ""],
            &[pick(de, "Status", "Status"), ""],
        ]),
        h(2, pick(de, "Ziele", "Goals")),
    ];
    out.extend(bullets(&[pick(de, "Ziel", "Goal")]));
    out.push(h(2, pick(de, "Hintergrund", "Background")));
    out.push(p(""));
    out.push(h(2, pick(de, "Anforderungen", "Requirements")));
    out.push(table(&[
        &[
            "#",
            pick(de, "Anforderung", "Requirement"),
            pick(de, "Priorität", "Priority"),
            pick(de, "Notizen", "Notes"),
        ],
        &["1", "", pick(de, "Hoch", "High"), ""],
    ]));
    out.push(h(2, pick(de, "Nicht im Umfang", "Out of scope")));
    out.extend(bullets(&[""]));
    out.push(h(2, pick(de, "Offene Fragen", "Open questions")));
    out.extend(bullets(&[""]));
    out
}

fn retrospective(de: bool) -> Vec<Value> {
    let mut out = vec![p(pick(
        de,
        "Zeitraum und Teilnehmende:",
        "Period and attendees:",
    ))];
    for (german, english) in [
        ("Was lief gut?", "What went well?"),
        ("Was lief nicht gut?", "What did not go well?"),
        ("Was probieren wir aus?", "What do we try next?"),
    ] {
        out.push(h(2, pick(de, german, english)));
        out.extend(bullets(&[""]));
    }
    out.push(h(2, pick(de, "Maßnahmen", "Actions")));
    out.extend(todos(&[pick(
        de,
        "Maßnahme, Verantwortliche",
        "Action, owner",
    )]));
    out
}

pub fn plan(de: bool) -> Vec<Value> {
    vec![
        status(pick(de, "IM PLAN", "ON TRACK"), "green"),
        h(2, pick(de, "Ziel", "Goal")),
        p(pick(
            de,
            "Was soll das Projekt erreichen?",
            "What should the project achieve?",
        )),
        h(2, pick(de, "Team", "Team")),
        table(&[
            &[pick(de, "Rolle", "Role"), pick(de, "Person", "Person")],
            &[pick(de, "Leitung", "Lead"), ""],
        ]),
        h(2, pick(de, "Meilensteine", "Milestones")),
        table(&[
            &[
                pick(de, "Meilenstein", "Milestone"),
                pick(de, "Termin", "Date"),
                pick(de, "Status", "Status"),
            ],
            &["", "", ""],
        ]),
        h(2, pick(de, "Risiken", "Risks")),
        panel(
            "warning",
            pick(
                de,
                "Risiken und Gegenmaßnahmen eintragen.",
                "List risks and mitigations.",
            ),
        ),
        h(2, pick(de, "Unterseiten", "Child pages")),
        child_pages(pick(de, "Unterseiten", "Child pages")),
    ]
}

pub const BUILTINS: [Builtin; 6] = [
    Builtin {
        id: "meeting",
        emoji: "📝",
        title: ("Besprechungsnotizen", "Meeting notes"),
        description: (
            "Agenda, Notizen und Aufgaben",
            "Agenda, notes and action items",
        ),
        build: meeting,
    },
    Builtin {
        id: "decision",
        emoji: "⚖️",
        title: ("Entscheidung", "Decision"),
        description: (
            "Optionen abwägen und festhalten",
            "Weigh options and record the outcome",
        ),
        build: decision,
    },
    Builtin {
        id: "howto",
        emoji: "📖",
        title: ("Anleitung", "How-to guide"),
        description: ("Schritt für Schritt erklären", "Explain step by step"),
        build: howto,
    },
    Builtin {
        id: "requirements",
        emoji: "📐",
        title: ("Produktanforderung", "Product requirements"),
        description: (
            "Ziele, Anforderungen und offene Fragen",
            "Goals, requirements and open questions",
        ),
        build: requirements,
    },
    Builtin {
        id: "retrospective",
        emoji: "🔁",
        title: ("Retrospektive", "Retrospective"),
        description: (
            "Gut, schlecht, nächste Schritte",
            "Went well, went badly, next steps",
        ),
        build: retrospective,
    },
    Builtin {
        id: "plan",
        emoji: "🗓️",
        title: ("Projektplan", "Project plan"),
        description: (
            "Ziel, Team, Meilensteine und Risiken",
            "Goal, team, milestones and risks",
        ),
        build: plan,
    },
];
