use super::{PART, Template, WORK, kind};

pub const CONSTRUCTION: Template = Template {
    name: "construction",
    types: &[
        kind(("Trade", "Gewerk"), "bookmark", "#e8710a", 1),
        kind(("Permit", "Genehmigung"), "flag", "#9334e6", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Planned", "Geplant"), "todo"),
        (("Ordered", "Beauftragt"), "progress"),
        (("On site", "Auf der Baustelle"), "progress"),
        (("Inspected", "Geprüft"), "progress"),
        (("Accepted", "Abgenommen"), "done"),
    ],
    questions: Some((
        "What is to be built:\n\nWho has to be finished before:\n\nDrawing and measures:",
        "Was gebaut wird:\n\nWer vorher fertig sein muss:\n\nZeichnung und Maße:",
    )),
    examples: &[
        (
            (
                "Foundation of the ticket house",
                "Fundament des Kassenhauses",
            ),
            2,
            0,
        ),
        (("Permit for the crane", "Genehmigung für den Kran"), 1, 1),
        (("Lay the power line", "Stromleitung verlegen"), 0, 0),
    ],
};

pub const SNAGS: Template = Template {
    name: "snags",
    types: &[
        kind(("Defect", "Mangel"), "bug_report", "#d93025", 1),
        kind(("Work left over", "Restarbeit"), "checklist", "#1a73e8", 1),
        PART,
    ],
    statuses: &[
        (("Found", "Festgestellt"), "todo"),
        (("Reported to the firm", "Der Firma gemeldet"), "progress"),
        (("Mended", "Behoben"), "progress"),
        (("Checked", "Nachgeprüft"), "done"),
    ],
    questions: Some((
        "Where exactly:\n\nWhat is wrong:\n\nMend it by:",
        "Wo genau:\n\nWas nicht stimmt:\n\nBeheben bis:",
    )),
    examples: &[
        (
            ("Scratch in the glass door", "Kratzer in der Glastür"),
            2,
            0,
        ),
        (("Railing is loose", "Geländer ist locker"), 1, 0),
        (("Take the scaffold down", "Gerüst abbauen"), 0, 1),
    ],
};

pub const TESTING: Template = Template {
    name: "testing",
    types: &[
        kind(("Test case", "Testfall"), "checklist", "#188038", 1),
        kind(("Fault", "Fehler"), "bug_report", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Ready to test", "Testbereit"), "todo"),
        (("Being tested", "Im Test"), "progress"),
        (("Failed", "Durchgefallen"), "progress"),
        (("Passed", "Bestanden"), "done"),
    ],
    questions: Some((
        "Before you start:\n\nSteps:\n\nWhat should happen:",
        "Vorbereitung:\n\nSchritte:\n\nWas geschehen soll:",
    )),
    examples: &[
        (
            ("Buy a ticket as a guest", "Als Gast eine Fahrkarte kaufen"),
            3,
            0,
        ),
        (
            (
                "Pay with a card that has expired",
                "Mit abgelaufener Karte zahlen",
            ),
            1,
            0,
        ),
        (
            (
                "The receipt has no date",
                "Auf der Quittung fehlt das Datum",
            ),
            0,
            1,
        ),
    ],
};

pub const REQUIREMENTS: Template = Template {
    name: "requirements",
    types: &[
        kind(("Requirement", "Anforderung"), "bookmark", "#188038", 1),
        kind(("Question", "Frage"), "flag", "#e8710a", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Collected", "Gesammelt"), "todo"),
        (("Being clarified", "In Klärung"), "progress"),
        (("Agreed", "Vereinbart"), "progress"),
        (("Built", "Umgesetzt"), "progress"),
        (("Proven", "Nachgewiesen"), "done"),
    ],
    questions: Some((
        "Who needs it and why:\n\nIt is met when:\n\nWhat it depends on:",
        "Wer es braucht und wofür:\n\nErfüllt ist es, wenn:\n\nWovon es abhängt:",
    )),
    examples: &[
        (
            (
                "Tickets are valid without a network",
                "Fahrkarten gelten ohne Netz",
            ),
            2,
            0,
        ),
        (
            ("Prices in two currencies", "Preise in zwei Währungen"),
            1,
            0,
        ),
        (("Who may give a refund?", "Wer darf erstatten?"), 0, 1),
    ],
};
