use super::{PART, Template, WORK, kind};

pub const EXPENSES: Template = Template {
    name: "expenses",
    types: &[
        kind(("Expense", "Auslage"), "checklist", "#188038", 1),
        kind(("Journey", "Reise"), "rocket_launch", "#129eaf", 1),
        PART,
    ],
    statuses: &[
        (("Handed in", "Eingereicht"), "todo"),
        (("Being checked", "In Prüfung"), "progress"),
        (("Approved", "Genehmigt"), "progress"),
        (("Paid out", "Ausgezahlt"), "done"),
        (("Refused", "Abgelehnt"), "done"),
    ],
    questions: Some((
        "What for:\n\nAmount and date:\n\nThe receipt is attached:",
        "Wofür:\n\nBetrag und Datum:\n\nBeleg hängt an:",
    )),
    examples: &[
        (
            ("Train to the harbour fair", "Bahnfahrt zur Hafenmesse"),
            2,
            0,
        ),
        (("New work gloves", "Neue Arbeitshandschuhe"), 1, 0),
        (
            ("Three days in the shipyard", "Drei Tage in der Werft"),
            0,
            1,
        ),
    ],
};

pub const BUDGET: Template = Template {
    name: "budget",
    types: &[
        kind(
            ("Item of the budget", "Haushaltsposten"),
            "bookmark",
            "#188038",
            1,
        ),
        kind(("Change", "Änderung"), "flag", "#e8710a", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Asked for", "Angemeldet"), "todo"),
        (("Being negotiated", "In Abstimmung"), "progress"),
        (("Decided", "Beschlossen"), "progress"),
        (("Settled", "Abgerechnet"), "done"),
    ],
    questions: Some((
        "Amount and year:\n\nWhat it pays for:\n\nWhat happens without it:",
        "Betrag und Jahr:\n\nWas davon bezahlt wird:\n\nWas ohne ihn geschieht:",
    )),
    examples: &[
        (("Paint for two ferries", "Anstrich für zwei Fähren"), 2, 0),
        (("Fuel for the summer", "Treibstoff für den Sommer"), 1, 0),
        (
            ("Compare with last year", "Mit dem Vorjahr vergleichen"),
            0,
            2,
        ),
    ],
};

pub const APPRAISALS: Template = Template {
    name: "appraisals",
    types: &[
        kind(("Conversation", "Gespräch"), "bookmark", "#9334e6", 1),
        kind(("Goal", "Ziel"), "flag", "#188038", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Planned", "Geplant"), "todo"),
        (("Being prepared", "In Vorbereitung"), "progress"),
        (("Held", "Geführt"), "progress"),
        (("Agreed", "Vereinbart"), "done"),
    ],
    questions: Some((
        "What went well:\n\nWhat should change:\n\nWhat we agree on:",
        "Was gut lief:\n\nWas sich ändern soll:\n\nWas wir vereinbaren:",
    )),
    examples: &[
        (
            (
                "Conversation with the pier team",
                "Gespräch mit dem Steg-Team",
            ),
            2,
            0,
        ),
        (
            (
                "Learn to steer the small ferry",
                "Die kleine Fähre steuern lernen",
            ),
            1,
            1,
        ),
        (
            (
                "Set the dates for spring",
                "Termine für das Frühjahr festlegen",
            ),
            0,
            2,
        ),
    ],
};

pub const RIGHTS: Template = Template {
    name: "rights",
    types: &[
        kind(("Case", "Fall"), "bug_report", "#d93025", 1),
        kind(("Registration", "Anmeldung"), "bookmark", "#1a73e8", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Reported", "Gemeldet"), "todo"),
        (("Being examined", "In Prüfung"), "progress"),
        (
            ("Other side written to", "Gegenseite angeschrieben"),
            "progress",
        ),
        (("Closed", "Abgeschlossen"), "done"),
    ],
    questions: Some((
        "What is ours:\n\nWho uses it, and where:\n\nProof and deadlines:",
        "Was uns gehört:\n\nWer es nutzt und wo:\n\nBelege und Fristen:",
    )),
    examples: &[
        (
            (
                "Our ship on the cups of a shop",
                "Unser Schiff auf Tassen eines Ladens",
            ),
            2,
            0,
        ),
        (("Register the new name", "Den neuen Namen anmelden"), 1, 1),
        (("Collect the proof", "Belege sammeln"), 0, 2),
    ],
};
