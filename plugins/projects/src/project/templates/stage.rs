use super::{PART, Template, WORK, kind};

pub const SOCIAL: Template = Template {
    name: "social",
    types: &[
        kind(("Post", "Beitrag"), "bookmark", "#9334e6", 1),
        kind(("Reply", "Antwort"), "checklist", "#129eaf", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Idea", "Idee"), "todo"),
        (("Being written", "In Arbeit"), "progress"),
        (("Approved", "Freigegeben"), "progress"),
        (("Published", "Veröffentlicht"), "done"),
    ],
    questions: Some((
        "Where it appears:\n\nText and picture:\n\nWhat people should do:",
        "Wo es erscheint:\n\nText und Bild:\n\nWas die Leute tun sollen:",
    )),
    examples: &[
        (
            ("First ferry of the season", "Erste Fähre der Saison"),
            2,
            0,
        ),
        (
            ("A day in the engine room", "Ein Tag im Maschinenraum"),
            1,
            0,
        ),
        (
            (
                "Answer the questions about dogs",
                "Fragen zu Hunden beantworten",
            ),
            0,
            1,
        ),
    ],
};

pub const RUNDOWN: Template = Template {
    name: "rundown",
    types: &[
        kind(("Item", "Programmpunkt"), "bookmark", "#e8710a", 1),
        kind(("Speaker", "Mitwirkende"), "flag", "#9334e6", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Open", "Offen"), "todo"),
        (("Confirmed", "Bestätigt"), "progress"),
        (("On stage", "Auf der Bühne"), "progress"),
        (("Over", "Vorbei"), "done"),
    ],
    questions: Some((
        "Starts at, takes:\n\nWho is on stage:\n\nSound, light, pictures:",
        "Beginn und Dauer:\n\nWer auf der Bühne ist:\n\nTon, Licht, Bilder:",
    )),
    examples: &[
        (("Welcome on the pier", "Begrüßung am Steg"), 2, 0),
        (("Test the microphones", "Mikrofone testen"), 1, 2),
        (
            ("Hand over the captain’s cap", "Übergabe der Kapitänsmütze"),
            0,
            0,
        ),
    ],
};

pub const AUDIT: Template = Template {
    name: "audit",
    types: &[
        kind(("Page", "Seite"), "bookmark", "#1a73e8", 1),
        kind(("Finding", "Befund"), "bug_report", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("To be read", "Zu lesen"), "todo"),
        (("Being judged", "In Bewertung"), "progress"),
        (("To be changed", "Zu ändern"), "progress"),
        (("Good", "In Ordnung"), "done"),
        (("Taken down", "Entfernt"), "done"),
    ],
    questions: Some((
        "Address of the page:\n\nWho needs it:\n\nKeep, change or take down:",
        "Adresse der Seite:\n\nWer sie braucht:\n\nBehalten, ändern oder entfernen:",
    )),
    examples: &[
        (
            (
                "Prices of 2024 are still there",
                "Preise von 2024 stehen noch da",
            ),
            2,
            1,
        ),
        (("Two pages about parking", "Zwei Seiten zum Parken"), 1, 1),
        (("List every page", "Alle Seiten auflisten"), 0, 2),
    ],
};

pub const PERSONAL: Template = Template {
    name: "personal",
    types: &[
        WORK,
        kind(("Habit", "Gewohnheit"), "flag", "#188038", 1),
        PART,
    ],
    statuses: &[
        (("Some day", "Irgendwann"), "todo"),
        (("This week", "Diese Woche"), "todo"),
        (("Today", "Heute"), "progress"),
        (("Done", "Erledigt"), "done"),
    ],
    questions: None,
    examples: &[
        (
            ("Renew the boat licence", "Bootsführerschein verlängern"),
            2,
            0,
        ),
        (("Call the dentist", "Beim Zahnarzt anrufen"), 1, 0),
        (
            ("Swim twice a week", "Zweimal in der Woche schwimmen"),
            0,
            1,
        ),
    ],
};
