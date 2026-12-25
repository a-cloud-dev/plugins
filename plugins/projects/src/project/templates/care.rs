use super::{PART, Template, WORK, kind};

pub const INCIDENTS: Template = Template {
    name: "incidents",
    types: &[
        kind(("Incident", "Störung"), "bug_report", "#d93025", 1),
        kind(("Follow-up", "Nacharbeit"), "checklist", "#1a73e8", 1),
        PART,
    ],
    statuses: &[
        (("Reported", "Gemeldet"), "todo"),
        (("Being looked into", "In Untersuchung"), "progress"),
        (("Running again", "Läuft wieder"), "progress"),
        (("Learned from", "Ausgewertet"), "done"),
    ],
    questions: Some((
        "What does not work:\n\nSince when, for whom:\n\nWhat was the cause:",
        "Was nicht geht:\n\nSeit wann, für wen:\n\nWas die Ursache war:",
    )),
    examples: &[
        (
            (
                "Card reader at pier 2 is dead",
                "Kartenleser an Steg 2 ist tot",
            ),
            1,
            0,
        ),
        (
            (
                "Displays show last week",
                "Anzeigen zeigen die letzte Woche",
            ),
            2,
            0,
        ),
        (
            (
                "A second line for the ticket office",
                "Eine zweite Leitung für die Kasse",
            ),
            0,
            1,
        ),
    ],
};

pub const COMPLAINTS: Template = Template {
    name: "complaints",
    types: &[
        kind(("Complaint", "Beschwerde"), "bookmark", "#188038", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Received", "Eingegangen"), "todo"),
        (("Being checked", "In Prüfung"), "progress"),
        (("Answered", "Beantwortet"), "progress"),
        (("Settled", "Geklärt"), "done"),
    ],
    questions: Some((
        "What happened:\n\nWhat is expected of us:\n\nWhat we offered:",
        "Was passiert ist:\n\nWas erwartet wird:\n\nWas wir angeboten haben:",
    )),
    examples: &[
        (
            (
                "Luggage was left on the pier",
                "Gepäck blieb am Steg stehen",
            ),
            1,
            0,
        ),
        (
            (
                "The ferry left five minutes early",
                "Die Fähre fuhr fünf Minuten zu früh",
            ),
            0,
            0,
        ),
        (
            (
                "Refund for a cancelled trip",
                "Erstattung für eine ausgefallene Fahrt",
            ),
            2,
            0,
        ),
    ],
};

pub const CONTRACTS: Template = Template {
    name: "contracts",
    types: &[
        kind(("Contract", "Vertrag"), "checklist", "#1a73e8", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Requested", "Angefragt"), "todo"),
        (("Being drafted", "In Erstellung"), "progress"),
        (("With the other side", "Bei der Gegenseite"), "progress"),
        (("Signed", "Unterschrieben"), "done"),
        (("Dropped", "Verworfen"), "done"),
    ],
    questions: Some((
        "With whom:\n\nWhat it covers:\n\nRuns until, notice by:",
        "Mit wem:\n\nWas geregelt wird:\n\nLäuft bis, kündbar bis:",
    )),
    examples: &[
        (("Berth for the winter", "Liegeplatz für den Winter"), 2, 0),
        (
            ("Cleaning of the waiting room", "Reinigung des Warteraums"),
            1,
            0,
        ),
        (
            ("Insurance of the new ferry", "Versicherung der neuen Fähre"),
            0,
            0,
        ),
    ],
};

pub const CLOSING: Template = Template {
    name: "closing",
    types: &[
        kind(("Month", "Monat"), "flag", "#e8710a", 0),
        kind(("Step", "Schritt"), "checklist", "#1a73e8", 1),
        PART,
    ],
    statuses: &[
        (("Open", "Offen"), "todo"),
        (("In progress", "In Arbeit"), "progress"),
        (("Being checked", "In Prüfung"), "progress"),
        (("Closed", "Abgeschlossen"), "done"),
    ],
    questions: Some((
        "What it needs:\n\nWho checks it:\n\nDue on working day:",
        "Was es braucht:\n\nWer es prüft:\n\nFällig am Arbeitstag:",
    )),
    examples: &[
        (
            (
                "Count the cash of all offices",
                "Kassen aller Schalter zählen",
            ),
            1,
            1,
        ),
        (
            ("Match the card payments", "Kartenzahlungen abgleichen"),
            0,
            1,
        ),
        (("Bill the freight", "Fracht abrechnen"), 0, 1),
    ],
};
