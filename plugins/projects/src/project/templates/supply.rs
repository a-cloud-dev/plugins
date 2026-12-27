use super::{PART, Template, WORK, kind};

pub const ORDERS: Template = Template {
    name: "orders",
    types: &[
        kind(("Order", "Auftrag"), "bookmark", "#188038", 1),
        kind(("Return", "Rückgabe"), "flag", "#e8710a", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Received", "Eingegangen"), "todo"),
        (("Being packed", "Wird gepackt"), "progress"),
        (("On the way", "Unterwegs"), "progress"),
        (("Delivered", "Zugestellt"), "progress"),
        (("Paid", "Bezahlt"), "done"),
    ],
    questions: Some((
        "What was ordered:\n\nWhere to:\n\nPromised for:",
        "Was bestellt wurde:\n\nWohin:\n\nZugesagt für:",
    )),
    examples: &[
        (
            (
                "Twenty charts for the sailing school",
                "Zwanzig Seekarten für die Segelschule",
            ),
            2,
            0,
        ),
        (
            ("A flag for the museum", "Eine Flagge für das Museum"),
            1,
            0,
        ),
        (("Rope in the wrong length", "Tau in falscher Länge"), 0, 1),
    ],
};

pub const TENDERS: Template = Template {
    name: "tenders",
    types: &[
        kind(("Tender", "Ausschreibung"), "bookmark", "#188038", 1),
        kind(("Question", "Rückfrage"), "checklist", "#1a73e8", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Found", "Gefunden"), "todo"),
        (("Do we take part?", "Machen wir mit?"), "progress"),
        (("Offer being written", "Angebot in Arbeit"), "progress"),
        (("Handed in", "Eingereicht"), "progress"),
        (("Won", "Gewonnen"), "done"),
        (("Lost or left out", "Verloren oder ausgelassen"), "done"),
    ],
    questions: Some((
        "Who asks:\n\nWhat is wanted:\n\nHand in by:\n\nWhat decides:",
        "Wer fragt an:\n\nWas gewünscht ist:\n\nAbgabe bis:\n\nWas entscheidet:",
    )),
    examples: &[
        (
            ("Night ferry for the island", "Nachtfähre für die Insel"),
            2,
            0,
        ),
        (
            ("Cleaning of the terminal", "Reinigung des Terminals"),
            0,
            0,
        ),
        (
            (
                "Ask how many trips are expected",
                "Nachfragen, wie viele Fahrten erwartet werden",
            ),
            0,
            1,
        ),
    ],
};

pub const GRANTS: Template = Template {
    name: "grants",
    types: &[
        kind(("Application", "Antrag"), "bookmark", "#188038", 1),
        kind(("Report", "Nachweis"), "checklist", "#1a73e8", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Looked up", "Vorgemerkt"), "todo"),
        (("Being written", "In Arbeit"), "progress"),
        (("Handed in", "Eingereicht"), "progress"),
        (("Approved, running", "Bewilligt, läuft"), "progress"),
        (("Reported", "Abgerechnet"), "done"),
        (("Refused", "Abgelehnt"), "done"),
    ],
    questions: Some((
        "Who gives the money:\n\nWhat for:\n\nHow much:\n\nHand in by:",
        "Wer fördert:\n\nWofür:\n\nWie viel:\n\nAbgabe bis:",
    )),
    examples: &[
        (
            (
                "Solar roof for the boat house",
                "Solardach für das Bootshaus",
            ),
            1,
            0,
        ),
        (
            ("Swimming lessons for children", "Schwimmkurse für Kinder"),
            3,
            0,
        ),
        (
            (
                "Interim report on the swimming lessons",
                "Zwischenbericht zu den Schwimmkursen",
            ),
            0,
            1,
        ),
    ],
};

pub const MAINTENANCE: Template = Template {
    name: "maintenance",
    types: &[
        kind(("Check", "Prüfung"), "checklist", "#1a73e8", 1),
        kind(("Repair", "Reparatur"), "bug_report", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Due", "Fällig"), "todo"),
        (("Planned", "Eingeplant"), "progress"),
        (("Being worked on", "In Arbeit"), "progress"),
        (("Waiting for parts", "Wartet auf Teile"), "progress"),
        (("Runs again", "Läuft wieder"), "done"),
    ],
    questions: Some((
        "Which machine or room:\n\nWhat was noticed:\n\nMay it be used until then:",
        "Welche Maschine oder welcher Raum:\n\nWas aufgefallen ist:\n\nDarf es bis dahin benutzt werden:",
    )),
    examples: &[
        (
            ("Yearly check of the crane", "Jährliche Prüfung des Krans"),
            1,
            0,
        ),
        (
            ("The door of hall 2 jams", "Das Tor von Halle 2 klemmt"),
            3,
            1,
        ),
        (
            ("Replace the fire extinguishers", "Feuerlöscher austauschen"),
            0,
            2,
        ),
    ],
};

pub const STOCK: Template = Template {
    name: "stock",
    types: &[
        kind(("Device", "Gerät"), "bookmark", "#188038", 1),
        kind(("Loan", "Ausleihe"), "rocket_launch", "#129eaf", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Ordered", "Bestellt"), "todo"),
        (("In the cupboard", "Im Schrank"), "progress"),
        (("Handed out", "Ausgegeben"), "progress"),
        (("Being repaired", "In Reparatur"), "progress"),
        (("Taken out of use", "Ausgemustert"), "done"),
    ],
    questions: Some((
        "Which device:\n\nWhere it is:\n\nWarranty until:",
        "Welches Gerät:\n\nWo es ist:\n\nGarantie bis:",
    )),
    examples: &[
        (("Radio set 7", "Funkgerät 7"), 2, 0),
        (
            (
                "Projector for the harbour festival",
                "Beamer für das Hafenfest",
            ),
            1,
            1,
        ),
        (
            ("Tablet with a broken glass", "Tablet mit gesprungenem Glas"),
            3,
            0,
        ),
    ],
};
