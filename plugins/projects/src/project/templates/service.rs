use super::{PART, Template, WORK, kind};

pub const FEEDBACK: Template = Template {
    name: "feedback",
    types: &[
        kind(("Remark", "Rückmeldung"), "bookmark", "#1a73e8", 1),
        kind(("Wish", "Wunsch"), "flag", "#9334e6", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("New", "Neu"), "todo"),
        (("Being sorted", "Wird eingeordnet"), "progress"),
        (("Taken up", "Aufgenommen"), "progress"),
        (("Answered", "Beantwortet"), "done"),
        (("Not planned", "Nicht geplant"), "done"),
    ],
    questions: Some((
        "What the customer said:\n\nHow many said the same:\n\nWhat it means for us:",
        "Was gesagt wurde:\n\nWie viele dasselbe sagen:\n\nWas es für uns bedeutet:",
    )),
    examples: &[
        (
            (
                "The timetable is hard to read",
                "Der Fahrplan ist schwer zu lesen",
            ),
            2,
            0,
        ),
        (
            ("Sell tickets on board", "Fahrkarten an Bord verkaufen"),
            1,
            1,
        ),
        (
            (
                "Thank the guests who wrote",
                "Den Gästen für ihre Post danken",
            ),
            0,
            2,
        ),
    ],
};

pub const CUSTOMERS: Template = Template {
    name: "customers",
    types: &[
        kind(("Customer", "Kunde"), "bookmark", "#188038", 1),
        kind(("Meeting", "Termin"), "flag", "#129eaf", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Signed", "Unterschrieben"), "todo"),
        (("Being set up", "Wird eingerichtet"), "progress"),
        (("Being trained", "In Schulung"), "progress"),
        (("Running", "Läuft"), "done"),
    ],
    questions: Some((
        "Who decides, who works with it:\n\nGoal of the first month:\n\nAgreed dates:",
        "Wer entscheidet, wer damit arbeitet:\n\nZiel des ersten Monats:\n\nVereinbarte Termine:",
    )),
    examples: &[
        (
            (
                "Sailing school at the north pier",
                "Segelschule am Nordsteg",
            ),
            2,
            0,
        ),
        (
            (
                "First talk with the island hotel",
                "Erstes Gespräch mit dem Inselhotel",
            ),
            1,
            1,
        ),
        (
            ("Send the welcome folder", "Willkommensmappe schicken"),
            0,
            2,
        ),
    ],
};

pub const CHANGES: Template = Template {
    name: "changes",
    types: &[
        kind(("Change", "Änderung"), "bookmark", "#e8710a", 1),
        kind(
            ("Urgent change", "Dringende Änderung"),
            "bolt",
            "#d93025",
            1,
        ),
        WORK,
        PART,
    ],
    statuses: &[
        (("Asked for", "Beantragt"), "todo"),
        (("Being weighed", "Wird bewertet"), "progress"),
        (("Approved", "Freigegeben"), "progress"),
        (("Under way", "In Umsetzung"), "progress"),
        (("Finished", "Abgeschlossen"), "done"),
        (("Taken back", "Zurückgenommen"), "done"),
    ],
    questions: Some((
        "What changes and why:\n\nWhen, and who notices it:\n\nThe way back:",
        "Was sich ändert und warum:\n\nWann, und wer es merkt:\n\nDer Weg zurück:",
    )),
    examples: &[
        (
            ("Renew the ticket server", "Fahrkartenserver erneuern"),
            2,
            0,
        ),
        (
            (
                "Close the hole in the radio login",
                "Lücke in der Funkanmeldung schließen",
            ),
            1,
            1,
        ),
        (
            (
                "Tell everybody about Sunday night",
                "Alle über Sonntagnacht informieren",
            ),
            0,
            2,
        ),
    ],
};

pub const ACCESS: Template = Template {
    name: "access",
    types: &[
        kind(("Access", "Zugang"), "bookmark", "#1a73e8", 1),
        kind(("Review", "Überprüfung"), "checklist", "#129eaf", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Asked for", "Angefragt"), "todo"),
        (
            (
                "With the person in charge",
                "Bei der verantwortlichen Person",
            ),
            "progress",
        ),
        (("Granted", "Eingerichtet"), "done"),
        (("Refused", "Abgelehnt"), "done"),
        (("Ended", "Beendet"), "done"),
    ],
    questions: Some((
        "For whom:\n\nWhat for:\n\nUntil when:",
        "Für wen:\n\nWofür:\n\nBis wann:",
    )),
    examples: &[
        (
            ("Key to the engine room", "Schlüssel für den Maschinenraum"),
            2,
            0,
        ),
        (
            (
                "Go through all accounts of the harbour office",
                "Alle Konten des Hafenbüros durchgehen",
            ),
            1,
            1,
        ),
        (
            (
                "Take back the badge of the summer crew",
                "Ausweise der Sommermannschaft einsammeln",
            ),
            0,
            2,
        ),
    ],
};

pub const MOVING: Template = Template {
    name: "moving",
    types: &[
        kind(("Part to move", "Umzugsteil"), "bookmark", "#9334e6", 1),
        kind(("Finding", "Befund"), "bug_report", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("To move", "Offen"), "todo"),
        (("Being moved", "Im Umzug"), "progress"),
        (("Being compared", "Im Vergleich"), "progress"),
        (("Switched over", "Umgeschaltet"), "done"),
    ],
    questions: Some((
        "From where to where:\n\nHow it is compared:\n\nWho has to be told:",
        "Von wo nach wo:\n\nWie verglichen wird:\n\nWer es wissen muss:",
    )),
    examples: &[
        (
            (
                "Passenger lists of the last ten years",
                "Passagierlisten der letzten zehn Jahre",
            ),
            2,
            0,
        ),
        (
            (
                "Names with accents arrive broken",
                "Namen mit Akzenten kommen falsch an",
            ),
            1,
            1,
        ),
        (
            ("Switch off the old server", "Alten Server abschalten"),
            0,
            2,
        ),
    ],
};
