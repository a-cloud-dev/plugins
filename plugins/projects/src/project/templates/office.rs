use super::{PART, Template, WORK, kind};

pub const HIRING: Template = Template {
    name: "hiring",
    types: &[
        kind(("Candidate", "Bewerbung"), "bookmark", "#188038", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Received", "Eingegangen"), "todo"),
        (("First talk", "Erstgespräch"), "progress"),
        (("Interview", "Vorstellung"), "progress"),
        (("Offer", "Angebot"), "progress"),
        (("Hired", "Eingestellt"), "done"),
        (("Declined", "Abgesagt"), "done"),
    ],
    questions: Some((
        "Position:\n\nWhat speaks for it:\n\nOpen questions:",
        "Stelle:\n\nWas dafür spricht:\n\nOffene Fragen:",
    )),
    examples: &[
        (
            ("Example person A, deckhand", "Beispielperson A, Deck"),
            1,
            0,
        ),
        (
            ("Example person B, ticket office", "Beispielperson B, Kasse"),
            0,
            0,
        ),
        (
            (
                "Write the advert for the office",
                "Anzeige fürs Büro schreiben",
            ),
            0,
            1,
        ),
    ],
};

pub const PURCHASING: Template = Template {
    name: "purchasing",
    types: &[
        kind(("Request", "Bedarf"), "bookmark", "#188038", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Requested", "Angefragt"), "todo"),
        (("In approval", "In Freigabe"), "progress"),
        (("Ordered", "Bestellt"), "progress"),
        (("Received", "Geliefert"), "done"),
        (("Refused", "Abgelehnt"), "done"),
    ],
    questions: Some((
        "What and how many:\n\nWhat for:\n\nBy when:",
        "Was und wie viel:\n\nWofür:\n\nBis wann:",
    )),
    examples: &[
        (("Forty life jackets", "Vierzig Schwimmwesten"), 1, 0),
        (
            ("A printer for the ticket office", "Drucker für die Kasse"),
            2,
            0,
        ),
        (("Coffee for the crew", "Kaffee für die Crew"), 3, 0),
    ],
};

pub const IDEAS: Template = Template {
    name: "ideas",
    types: &[
        kind(("Goal", "Ziel"), "bolt", "#9334e6", 0),
        kind(("Idea", "Idee"), "rocket_launch", "#129eaf", 1),
        kind(
            ("Step", "Schritt"),
            "subdirectory_arrow_right",
            "#5f6368",
            2,
        ),
    ],
    statuses: &[
        (("New", "Neu"), "todo"),
        (("Looked into", "In Klärung"), "progress"),
        (("Next", "Als Nächstes"), "progress"),
        (("Being built", "Im Bau"), "progress"),
        (("Out", "Fertig"), "done"),
        (("Not now", "Nicht jetzt"), "done"),
    ],
    questions: Some((
        "Which problem it solves:\n\nFor whom:\n\nHow we find out if it helps:",
        "Welches Problem es löst:\n\nFür wen:\n\nWie wir merken, ob es hilft:",
    )),
    examples: &[
        (
            (
                "Show free seats before boarding",
                "Freie Plätze vor dem Einsteigen zeigen",
            ),
            2,
            1,
        ),
        (("A quiet deck", "Ein ruhiges Deck"), 0, 1),
        (("Tickets as a gift", "Fahrkarten verschenken"), 1, 1),
    ],
};
