use super::{PART, Template, WORK, kind};

pub const STRATEGY: Template = Template {
    name: "strategy",
    types: &[
        kind(("Bet", "Vorhaben"), "flag", "#9334e6", 1),
        kind(("Finding", "Erkenntnis"), "checklist", "#129eaf", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Suggested", "Vorgeschlagen"), "todo"),
        (("Being examined", "In Prüfung"), "progress"),
        (("Being pursued", "Wird verfolgt"), "progress"),
        (("Reached", "Erreicht"), "done"),
        (("Given up", "Aufgegeben"), "done"),
    ],
    questions: Some((
        "Whose problem it solves:\n\nWhat we believe:\n\nHow we will know:",
        "Wessen Problem es löst:\n\nWas wir annehmen:\n\nWoran wir es merken:",
    )),
    examples: &[
        (
            ("Tickets without printing", "Fahrkarten ohne Ausdruck"),
            2,
            0,
        ),
        (
            (
                "Commuters book on the evening before",
                "Pendler buchen am Vorabend",
            ),
            1,
            1,
        ),
        (
            (
                "Compare the prices of three ferries",
                "Preise von drei Fähren vergleichen",
            ),
            0,
            2,
        ),
    ],
};

pub const PARTNERS: Template = Template {
    name: "partners",
    types: &[
        kind(("Partner", "Partner"), "bookmark", "#1a73e8", 1),
        kind(("Joint action", "Gemeinsame Aktion"), "flag", "#188038", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Idea", "Idee"), "todo"),
        (("In talks", "Im Gespräch"), "progress"),
        (("Agreed", "Vereinbart"), "progress"),
        (("Running", "Läuft"), "done"),
        (("Ended", "Beendet"), "done"),
    ],
    questions: Some((
        "What both sides gain:\n\nWho speaks with whom:\n\nAgreed until:",
        "Was beide davon haben:\n\nWer mit wem spricht:\n\nVereinbart bis:",
    )),
    examples: &[
        (("The maritime museum", "Das Schifffahrtsmuseum"), 2, 0),
        (
            (
                "One ticket for ferry and museum",
                "Eine Karte für Fähre und Museum",
            ),
            1,
            1,
        ),
        (
            ("Exchange logos and texts", "Logos und Texte austauschen"),
            0,
            2,
        ),
    ],
};

pub const ABSENCES: Template = Template {
    name: "absences",
    types: &[
        kind(("Time off", "Abwesenheit"), "bookmark", "#188038", 1),
        kind(("Stand-in", "Vertretung"), "checklist", "#e8710a", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Asked for", "Beantragt"), "todo"),
        (
            ("Stand-in being found", "Vertretung wird gesucht"),
            "progress",
        ),
        (("Approved", "Genehmigt"), "done"),
        (("Refused", "Abgelehnt"), "done"),
    ],
    questions: Some((
        "From and until:\n\nWho stands in:\n\nWhat must not wait:",
        "Von und bis:\n\nWer vertritt:\n\nWas nicht warten darf:",
    )),
    examples: &[
        (("Two weeks in August", "Zwei Wochen im August"), 2, 0),
        (
            ("Evening shift on the pier", "Spätschicht am Anleger"),
            1,
            1,
        ),
        (
            (
                "Plan the days between the years",
                "Tage zwischen den Jahren planen",
            ),
            0,
            2,
        ),
    ],
};

pub const DONATIONS: Template = Template {
    name: "donations",
    types: &[
        kind(("Donation", "Spende"), "bookmark", "#188038", 1),
        kind(("Appeal", "Aufruf"), "rocket_launch", "#9334e6", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Announced", "Angekündigt"), "todo"),
        (("Received", "Eingegangen"), "progress"),
        (
            ("Receipt being written", "Bescheinigung in Arbeit"),
            "progress",
        ),
        (("Thanked", "Bedankt"), "done"),
    ],
    questions: Some((
        "From whom:\n\nWhat it is meant for:\n\nReceipt wanted:",
        "Von wem:\n\nWofür sie gedacht ist:\n\nBescheinigung gewünscht:",
    )),
    examples: &[
        (
            (
                "A new mast for the training boat",
                "Ein neuer Mast für das Schulboot",
            ),
            2,
            0,
        ),
        (
            ("Letter before the summer party", "Brief vor dem Sommerfest"),
            1,
            1,
        ),
        (
            (
                "Bring the list of donors up to date",
                "Spenderliste auf Stand bringen",
            ),
            0,
            2,
        ),
    ],
};
