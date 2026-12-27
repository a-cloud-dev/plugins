use super::{PART, Template, WORK, kind};

pub const MARKETING: Template = Template {
    name: "marketing",
    types: &[
        kind(("Campaign", "Kampagne"), "flag", "#e8710a", 0),
        WORK,
        kind(("Asset", "Werbemittel"), "rocket_launch", "#129eaf", 1),
        PART,
    ],
    statuses: &[
        (("Ideas", "Ideen"), "todo"),
        (("Planned", "Geplant"), "todo"),
        (("In production", "In Arbeit"), "progress"),
        (("In approval", "In Freigabe"), "progress"),
        (("Live", "Veröffentlicht"), "done"),
    ],
    questions: Some((
        "Who should see it:\n\nWhat should they do:\n\nHow we know it worked:",
        "Wen wir erreichen wollen:\n\nWas sie tun sollen:\n\nWoran wir den Erfolg sehen:",
    )),
    examples: &[
        (
            (
                "Poster for the summer timetable",
                "Plakat zum Sommerfahrplan",
            ),
            2,
            1,
        ),
        (("Letter to regular guests", "Brief an Stammgäste"), 1, 1),
        (("Photos of the new ferry", "Fotos der neuen Fähre"), 4, 1),
    ],
};

pub const CONTENT: Template = Template {
    name: "content",
    types: &[
        kind(("Article", "Artikel"), "bookmark", "#188038", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Ideas", "Ideen"), "todo"),
        (("Writing", "Schreiben"), "progress"),
        (("Editing", "Lektorat"), "progress"),
        (("Scheduled", "Eingeplant"), "progress"),
        (("Published", "Erschienen"), "done"),
    ],
    questions: Some((
        "For whom:\n\nMain point:\n\nSources:",
        "Für wen:\n\nKernaussage:\n\nQuellen:",
    )),
    examples: &[
        (
            ("A day on the car ferry", "Ein Tag auf der Autofähre"),
            1,
            0,
        ),
        (("How tides are measured", "Wie man Gezeiten misst"), 0, 0),
        (
            ("Five walks along the coast", "Fünf Wege an der Küste"),
            3,
            0,
        ),
    ],
};

pub const DESIGN: Template = Template {
    name: "design",
    types: &[
        kind(("Topic", "Thema"), "bolt", "#9334e6", 0),
        kind(("Design", "Entwurf"), "bookmark", "#188038", 1),
        kind(("Correction", "Korrektur"), "bug_report", "#d93025", 1),
        PART,
    ],
    statuses: &[
        (("Requested", "Angefragt"), "todo"),
        (("Sketch", "Skizze"), "progress"),
        (("Feedback", "Rückmeldung"), "progress"),
        (("Final version", "Reinzeichnung"), "progress"),
        (("Handed over", "Übergeben"), "done"),
    ],
    questions: Some((
        "What it is for:\n\nSizes and formats:\n\nExamples we like:",
        "Wofür es ist:\n\nGrößen und Formate:\n\nBeispiele, die uns gefallen:",
    )),
    examples: &[
        (("Sign for the new pier", "Schild für den neuen Steg"), 1, 1),
        (
            ("Icons for the deck plan", "Zeichen für den Deckplan"),
            2,
            1,
        ),
        (("Colours of the flags", "Farben der Flaggen"), 4, 1),
    ],
};

pub const SALES: Template = Template {
    name: "sales",
    types: &[
        kind(("Deal", "Auftrag"), "bookmark", "#188038", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("New", "Neu"), "todo"),
        (("In contact", "Im Gespräch"), "progress"),
        (("Offer sent", "Angebot verschickt"), "progress"),
        (("Negotiation", "Verhandlung"), "progress"),
        (("Won", "Gewonnen"), "done"),
        (("Lost", "Verloren"), "done"),
    ],
    questions: Some((
        "Who decides:\n\nWhat they need:\n\nNext step:",
        "Wer entscheidet:\n\nWas gebraucht wird:\n\nNächster Schritt:",
    )),
    examples: &[
        (
            (
                "Season tickets for a school",
                "Saisonkarten für eine Schule",
            ),
            2,
            0,
        ),
        (
            ("Freight for the island shop", "Fracht für den Inselladen"),
            1,
            0,
        ),
        (("Charter for a wedding", "Charter für eine Hochzeit"), 4, 0),
    ],
};
