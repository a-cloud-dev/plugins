use super::{PART, Template, WORK, kind};

pub const SECURITY: Template = Template {
    name: "security",
    types: &[
        kind(("Weak spot", "Schwachstelle"), "bug_report", "#d93025", 1),
        kind(("Measure", "Maßnahme"), "flag", "#188038", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Reported", "Gemeldet"), "todo"),
        (("Being judged", "In Bewertung"), "progress"),
        (("Being closed", "Wird geschlossen"), "progress"),
        (("Being proven", "Im Nachweis"), "progress"),
        (("Closed", "Geschlossen"), "done"),
        (("Accepted", "Hingenommen"), "done"),
    ],
    questions: Some((
        "Where it is:\n\nWhat somebody could do with it:\n\nUntil when it has to be closed:",
        "Wo sie ist:\n\nWas jemand damit tun könnte:\n\nBis wann sie zu sein muss:",
    )),
    examples: &[
        (
            (
                "The gate opens with an old card",
                "Das Tor öffnet mit einer alten Karte",
            ),
            2,
            0,
        ),
        (
            (
                "Second step at every sign-in",
                "Zweiter Schritt bei jeder Anmeldung",
            ),
            1,
            1,
        ),
        (("Practise the emergency plan", "Notfallplan üben"), 0, 2),
    ],
};

pub const PRIVACY: Template = Template {
    name: "privacy",
    types: &[
        kind(("Request", "Anfrage"), "bookmark", "#1a73e8", 1),
        kind(("Incident", "Vorfall"), "bug_report", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Received", "Eingegangen"), "todo"),
        (
            ("Identity being checked", "Identität wird geprüft"),
            "progress",
        ),
        (("Being gathered", "Wird zusammengestellt"), "progress"),
        (("Answered", "Beantwortet"), "done"),
    ],
    questions: Some((
        "What is asked for: a copy, a correction or erasure\n\nReceived on:\n\nWhere the data is:",
        "Worum es geht: Auskunft, Berichtigung oder Löschung\n\nEingegangen am:\n\nWo die Daten liegen:",
    )),
    examples: &[
        (
            ("A guest asks for a copy", "Ein Gast bittet um Auskunft"),
            2,
            0,
        ),
        (
            (
                "List sent to the wrong address",
                "Liste an die falsche Adresse geschickt",
            ),
            1,
            1,
        ),
        (
            (
                "Renew the record of processing",
                "Verzeichnis der Verarbeitungen erneuern",
            ),
            0,
            2,
        ),
    ],
};

pub const CASES: Template = Template {
    name: "cases",
    types: &[
        kind(("Matter", "Fall"), "bookmark", "#9334e6", 1),
        kind(("Deadline", "Frist"), "flag", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Received", "Eingegangen"), "todo"),
        (("Being examined", "In Prüfung"), "progress"),
        (
            ("Waiting for the other side", "Wartet auf Gegenseite"),
            "progress",
        ),
        (("Settled", "Erledigt"), "done"),
    ],
    questions: Some((
        "Who is concerned:\n\nWhat it is about:\n\nNext deadline:",
        "Wer beteiligt ist:\n\nWorum es geht:\n\nNächste Frist:",
    )),
    examples: &[
        (("Damage at the landing stage", "Schaden am Anleger"), 2, 0),
        (
            ("Reply to the insurance", "Antwort an die Versicherung"),
            1,
            1,
        ),
        (
            (
                "Sort the papers of last year",
                "Unterlagen des Vorjahres ordnen",
            ),
            0,
            2,
        ),
    ],
};

pub const SUPPLIERS: Template = Template {
    name: "suppliers",
    types: &[
        kind(("Supplier", "Lieferant"), "bookmark", "#e8710a", 1),
        kind(("Assessment", "Bewertung"), "checklist", "#129eaf", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Suggested", "Vorgeschlagen"), "todo"),
        (("Being checked", "In Prüfung"), "progress"),
        (("On trial", "Auf Probe"), "progress"),
        (("Admitted", "Zugelassen"), "done"),
        (("Turned down", "Abgelehnt"), "done"),
    ],
    questions: Some((
        "What they deliver:\n\nProofs and certificates:\n\nWho could replace them:",
        "Was sie liefern:\n\nNachweise und Zertifikate:\n\nWer sie ersetzen könnte:",
    )),
    examples: &[
        (
            ("A second maker of ropes", "Ein zweiter Hersteller für Taue"),
            2,
            0,
        ),
        (
            (
                "Yearly talk with the paint maker",
                "Jahresgespräch mit dem Farbenhersteller",
            ),
            1,
            1,
        ),
        (
            ("Ask for new certificates", "Neue Zertifikate anfordern"),
            0,
            2,
        ),
    ],
};

pub const INVOICES: Template = Template {
    name: "invoices",
    types: &[
        kind(("Invoice", "Rechnung"), "bookmark", "#188038", 1),
        kind(("Query", "Rückfrage"), "bug_report", "#e8710a", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Received", "Eingegangen"), "todo"),
        (("Being checked", "In Prüfung"), "progress"),
        (("Released", "Freigegeben"), "progress"),
        (("Paid", "Bezahlt"), "done"),
        (("Sent back", "Zurückgeschickt"), "done"),
    ],
    questions: Some((
        "Number and amount:\n\nWhat was delivered:\n\nTo be paid by:",
        "Nummer und Betrag:\n\nWas geliefert wurde:\n\nZahlbar bis:",
    )),
    examples: &[
        (("Diesel for March", "Diesel für März"), 2, 0),
        (
            (
                "The amount does not fit the order",
                "Betrag passt nicht zur Bestellung",
            ),
            1,
            1,
        ),
        (
            (
                "Collect the receipts of the crew",
                "Belege der Mannschaft einsammeln",
            ),
            0,
            2,
        ),
    ],
};
