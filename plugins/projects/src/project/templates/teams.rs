use super::{BUG, PART, SUBTASK, TASK, Template, WORK, kind};

pub const BUGS: Template = Template {
    name: "bugs",
    types: &[BUG, TASK, SUBTASK],
    statuses: &[
        (("Reported", "Reported"), "todo"),
        (("Confirmed", "Confirmed"), "todo"),
        (("In Progress", "In Progress"), "progress"),
        (("In Test", "In Test"), "progress"),
        (("Done", "Done"), "done"),
    ],
    questions: Some((
        "What I did:\n\nWhat happened:\n\nWhat should have happened:",
        "Was ich getan habe:\n\nWas passiert ist:\n\nWas hätte passieren sollen:",
    )),
    examples: &[
        (
            (
                "The lamp at the pier flickers",
                "Die Lampe am Steg flackert",
            ),
            0,
            0,
        ),
        (
            (
                "The ticket machine prints twice",
                "Der Automat druckt doppelt",
            ),
            2,
            0,
        ),
        (
            (
                "The clock is an hour behind",
                "Die Uhr geht eine Stunde nach",
            ),
            4,
            0,
        ),
    ],
};

pub const TASKS: Template = Template {
    name: "tasks",
    types: &[TASK, SUBTASK],
    statuses: &[
        (("To Do", "To Do"), "todo"),
        (("In Progress", "In Progress"), "progress"),
        (("Done", "Done"), "done"),
    ],
    questions: None,
    examples: &[
        (("Order new ropes", "Neue Taue bestellen"), 0, 0),
        (("Paint the railing", "Geländer streichen"), 1, 0),
        (("Return the ladder", "Leiter zurückgeben"), 2, 0),
    ],
};

pub const EVENTS: Template = Template {
    name: "events",
    types: &[
        kind(("Event", "Veranstaltung"), "flag", "#e8710a", 0),
        WORK,
        PART,
    ],
    statuses: &[
        (("To plan", "Zu planen"), "todo"),
        (("Requested", "Angefragt"), "progress"),
        (("Confirmed", "Zugesagt"), "progress"),
        (("Done", "Erledigt"), "done"),
    ],
    questions: Some((
        "When and where:\n\nWho helps:\n\nWhat it may cost:",
        "Wann und wo:\n\nWer hilft:\n\nWas es kosten darf:",
    )),
    examples: &[
        (("Book the hall", "Halle buchen"), 2, 1),
        (("Find a band", "Band finden"), 1, 1),
        (("Print the invitations", "Einladungen drucken"), 0, 1),
    ],
};

pub const ONBOARDING: Template = Template {
    name: "onboarding",
    types: &[
        kind(("New person", "Neue Person"), "flag", "#e8710a", 0),
        WORK,
        PART,
    ],
    statuses: &[
        (("Before the first day", "Vor dem ersten Tag"), "todo"),
        (("First week", "Erste Woche"), "progress"),
        (("First months", "Erste Monate"), "progress"),
        (("Done", "Erledigt"), "done"),
    ],
    questions: None,
    examples: &[
        (
            ("Prepare desk and key", "Platz und Schlüssel vorbereiten"),
            0,
            1,
        ),
        (("Tour of the harbour", "Rundgang durch den Hafen"), 1, 1),
        (("Talk after four weeks", "Gespräch nach vier Wochen"), 2, 1),
    ],
};

pub const APPROVALS: Template = Template {
    name: "approvals",
    types: &[
        kind(("Document", "Dokument"), "checklist", "#1a73e8", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Draft", "Entwurf"), "todo"),
        (("In review", "In Prüfung"), "progress"),
        (("Changes wanted", "Zu ändern"), "progress"),
        (("Approved", "Freigegeben"), "done"),
        (("Rejected", "Abgelehnt"), "done"),
    ],
    questions: Some((
        "What is decided:\n\nWho has to agree:\n\nDeadline:",
        "Was entschieden wird:\n\nWer zustimmen muss:\n\nFrist:",
    )),
    examples: &[
        (
            ("Safety rules for the deck", "Sicherheitsregeln an Deck"),
            1,
            0,
        ),
        (("Lease of the kiosk", "Pacht des Kiosks"), 2, 0),
        (("House rules of the ferry", "Hausordnung der Fähre"), 3, 0),
    ],
};

pub const REQUESTS: Template = Template {
    name: "requests",
    types: &[
        kind(("Request", "Anfrage"), "bookmark", "#188038", 1),
        kind(("Fault", "Störung"), "bug_report", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("New", "Neu"), "todo"),
        (("With us", "Bei uns"), "progress"),
        (("Waiting for an answer", "Wartet auf Antwort"), "progress"),
        (("Solved", "Gelöst"), "done"),
    ],
    questions: Some((
        "What do you need:\n\nSince when:\n\nHow can we reach you:",
        "Was brauchst du:\n\nSeit wann:\n\nWie erreichen wir dich:",
    )),
    examples: &[
        (
            (
                "Lost umbrella on the evening ferry",
                "Schirm auf der Abendfähre verloren",
            ),
            1,
            0,
        ),
        (
            ("Group ticket for thirty", "Gruppenkarte für dreißig"),
            2,
            0,
        ),
        (("Key for the boathouse", "Schlüssel fürs Bootshaus"), 0, 0),
    ],
};
