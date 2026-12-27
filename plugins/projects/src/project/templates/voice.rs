use super::{PART, Template, WORK, kind};

pub const TRANSLATIONS: Template = Template {
    name: "translations",
    types: &[
        kind(("Text", "Text"), "bookmark", "#188038", 1),
        kind(("Term", "Begriff"), "flag", "#e8710a", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Waiting", "Wartet"), "todo"),
        (("Being translated", "In Übersetzung"), "progress"),
        (("Being read", "Im Lektorat"), "progress"),
        (("Published", "Veröffentlicht"), "done"),
    ],
    questions: Some((
        "From which language into which:\n\nWho reads it:\n\nWords that stay as they are:",
        "Aus welcher Sprache in welche:\n\nWer es liest:\n\nWörter, die so bleiben:",
    )),
    examples: &[
        (
            ("Safety notes in Danish", "Sicherheitshinweise auf Dänisch"),
            1,
            0,
        ),
        (
            (
                "Menu of the ferry in English",
                "Speisekarte der Fähre auf Englisch",
            ),
            2,
            0,
        ),
        (
            ("How do we say “berth”?", "Wie sagen wir „Liegeplatz“?"),
            0,
            1,
        ),
    ],
};

pub const NEWSLETTERS: Template = Template {
    name: "newsletters",
    types: &[
        kind(("Newsletter", "Ausgabe"), "rocket_launch", "#129eaf", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Topic", "Thema"), "todo"),
        (("Being written", "In Arbeit"), "progress"),
        (("Test mail", "Testmail"), "progress"),
        (
            ("Sent, being counted", "Verschickt, wird ausgewertet"),
            "progress",
        ),
        (("Evaluated", "Ausgewertet"), "done"),
    ],
    questions: Some((
        "Who gets it:\n\nThe one thing it should bring:\n\nSubject line:",
        "Wer sie bekommt:\n\nWas sie bewirken soll:\n\nBetreffzeile:",
    )),
    examples: &[
        (("Summer timetable", "Sommerfahrplan"), 1, 0),
        (
            ("Thanks to the volunteers", "Dank an die Freiwilligen"),
            2,
            0,
        ),
        (
            ("Collect topics for autumn", "Themen für den Herbst sammeln"),
            0,
            1,
        ),
    ],
};

pub const WEBSITE: Template = Template {
    name: "website",
    types: &[
        kind(("Page", "Seite"), "bookmark", "#188038", 1),
        kind(("Fault", "Fehler"), "bug_report", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("To Do", "Offen"), "todo"),
        (("Text and pictures", "Text und Bilder"), "progress"),
        (("Being built", "Im Aufbau"), "progress"),
        (("Being checked", "In Prüfung"), "progress"),
        (("Online", "Online"), "done"),
    ],
    questions: Some((
        "Who reads this page:\n\nWhat they should find:\n\nWhere it leads next:",
        "Wer diese Seite liest:\n\nWas man hier finden soll:\n\nWohin es weitergeht:",
    )),
    examples: &[
        (("Start page", "Startseite"), 2, 0),
        (("Prices and tickets", "Preise und Tickets"), 1, 0),
        (
            (
                "The map is empty on a phone",
                "Die Karte ist auf dem Handy leer",
            ),
            0,
            1,
        ),
    ],
};

pub const POLICIES: Template = Template {
    name: "policies",
    types: &[
        kind(("Policy", "Richtlinie"), "bookmark", "#188038", 1),
        kind(("Review", "Überprüfung"), "checklist", "#1a73e8", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Needed", "Gebraucht"), "todo"),
        (("Draft", "Entwurf"), "progress"),
        (("Being agreed", "In Abstimmung"), "progress"),
        (("In force", "In Kraft"), "done"),
        (("Replaced", "Ersetzt"), "done"),
    ],
    questions: Some((
        "For whom it holds:\n\nWhat it settles:\n\nLook at it again on:",
        "Für wen sie gilt:\n\nWas sie regelt:\n\nWieder prüfen am:",
    )),
    examples: &[
        (
            ("Travel by train first", "Reisen zuerst mit der Bahn"),
            1,
            0,
        ),
        (("Passwords and devices", "Passwörter und Geräte"), 2, 0),
        (
            (
                "Look at the rules for photos again",
                "Fotoregeln erneut prüfen",
            ),
            0,
            1,
        ),
    ],
};

pub const TRAINING: Template = Template {
    name: "training",
    types: &[
        kind(("Course", "Kurs"), "rocket_launch", "#129eaf", 1),
        kind(("Certificate", "Nachweis"), "flag", "#e8710a", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Wished for", "Gewünscht"), "todo"),
        (("Being prepared", "In Vorbereitung"), "progress"),
        (("Open for sign-up", "Anmeldung offen"), "progress"),
        (("Held", "Durchgeführt"), "progress"),
        (("Evaluated", "Ausgewertet"), "done"),
    ],
    questions: Some((
        "What people can do afterwards:\n\nFor whom:\n\nPlaces and date:",
        "Was man danach kann:\n\nFür wen:\n\nPlätze und Termin:",
    )),
    examples: &[
        (("First aid on board", "Erste Hilfe an Bord"), 2, 0),
        (("Radio certificate", "Funkzeugnis"), 1, 1),
        (
            (
                "Ask who needs a refresher",
                "Fragen, wer eine Auffrischung braucht",
            ),
            0,
            2,
        ),
    ],
};
