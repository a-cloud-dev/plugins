use super::{PART, Template, WORK, kind};

pub const MILESTONES: Template = Template {
    name: "milestones",
    types: &[
        kind(("Milestone", "Meilenstein"), "flag", "#e8710a", 0),
        kind(("Deliverable", "Ergebnis"), "bookmark", "#188038", 1),
        WORK,
        kind(("Risk", "Risiko"), "bug_report", "#d93025", 1),
        PART,
    ],
    statuses: &[
        (("Open", "Offen"), "todo"),
        (("Planned", "Geplant"), "todo"),
        (("In progress", "In Arbeit"), "progress"),
        (("Waiting", "Wartet"), "progress"),
        (("Accepted", "Abgenommen"), "done"),
    ],
    questions: Some((
        "What is handed over:\n\nWho accepts it:\n\nIt depends on:",
        "Was übergeben wird:\n\nWer es abnimmt:\n\nEs hängt ab von:",
    )),
    examples: &[
        (
            ("Permit for the new pier", "Genehmigung für den neuen Steg"),
            3,
        ),
        (("Plans from the engineer", "Pläne vom Ingenieurbüro"), 2),
        (("Order the piles", "Pfähle bestellen"), 0),
    ],
};

pub const LAUNCH: Template = Template {
    name: "launch",
    types: &[
        kind(("Area", "Bereich"), "bolt", "#9334e6", 0),
        kind(("Step", "Schritt"), "rocket_launch", "#129eaf", 1),
        kind(("Blocker", "Hindernis"), "bug_report", "#d93025", 1),
        PART,
    ],
    statuses: &[
        (("To prepare", "Vorzubereiten"), "todo"),
        (("In progress", "In Arbeit"), "progress"),
        (("Being checked", "In Prüfung"), "progress"),
        (("Ready", "Bereit"), "done"),
    ],
    questions: Some((
        "What has to be true on the day:\n\nWho says it is ready:",
        "Was am Tag stimmen muss:\n\nWer sagt, dass es bereit ist:",
    )),
    examples: &[
        (
            (
                "Try the booking with ten guests",
                "Buchung mit zehn Gästen ausprobieren",
            ),
            1,
        ),
        (("Tell the harbour office", "Hafenamt informieren"), 0),
        (("Prices on the website", "Preise auf der Website"), 2),
    ],
};

pub const RISKS: Template = Template {
    name: "risks",
    types: &[
        kind(("Risk", "Risiko"), "bug_report", "#d93025", 1),
        kind(("Measure", "Maßnahme"), "checklist", "#1a73e8", 1),
        PART,
    ],
    statuses: &[
        (("Seen", "Erkannt"), "todo"),
        (("Assessed", "Bewertet"), "progress"),
        (("Being reduced", "In Behandlung"), "progress"),
        (("Accepted", "Getragen"), "done"),
        (("Gone", "Erledigt"), "done"),
    ],
    questions: Some((
        "What could happen:\n\nHow likely and how bad:\n\nWhat we do about it:",
        "Was passieren könnte:\n\nWie wahrscheinlich und wie schlimm:\n\nWas wir dagegen tun:",
    )),
    examples: &[
        (
            ("Storm in the opening week", "Sturm in der Eröffnungswoche"),
            1,
        ),
        (
            (
                "Only one person knows the old engine",
                "Nur eine Person kennt die alte Maschine",
            ),
            2,
        ),
        (
            (
                "Spare part takes ten weeks",
                "Ersatzteil braucht zehn Wochen",
            ),
            0,
        ),
    ],
};

pub const RESEARCH: Template = Template {
    name: "research",
    types: &[
        kind(("Question", "Frage"), "bolt", "#9334e6", 0),
        kind(("Talk", "Gespräch"), "bookmark", "#188038", 1),
        kind(("Insight", "Erkenntnis"), "rocket_launch", "#129eaf", 1),
        PART,
    ],
    statuses: &[
        (("Planned", "Geplant"), "todo"),
        (("Arranged", "Verabredet"), "progress"),
        (("Being written up", "In Auswertung"), "progress"),
        (("Shared", "Geteilt"), "done"),
    ],
    questions: Some((
        "What we want to find out:\n\nWhom we ask:\n\nWhat we heard:",
        "Was wir herausfinden wollen:\n\nWen wir fragen:\n\nWas wir gehört haben:",
    )),
    examples: &[
        (
            (
                "Talk with a commuter",
                "Gespräch mit einer pendelnden Person",
            ),
            1,
        ),
        (
            (
                "Watch the queue on a Saturday",
                "Die Schlange am Samstag beobachten",
            ),
            0,
        ),
        (
            (
                "Why guests miss the last ferry",
                "Warum Gäste die letzte Fähre verpassen",
            ),
            2,
        ),
    ],
};
