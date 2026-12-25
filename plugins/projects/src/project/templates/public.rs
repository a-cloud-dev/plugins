use super::{PART, Template, WORK, kind};

pub const PRESS: Template = Template {
    name: "press",
    types: &[
        kind(("Enquiry", "Anfrage"), "bolt", "#e8710a", 1),
        kind(("News item", "Meldung"), "bookmark", "#1a73e8", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("New", "Neu"), "todo"),
        (("Being written", "In Arbeit"), "progress"),
        (("Being agreed", "In Abstimmung"), "progress"),
        (("Sent", "Verschickt"), "done"),
    ],
    questions: Some((
        "Who asks, for which medium:\n\nUntil when:\n\nWho may be quoted:",
        "Wer fragt, für welches Medium:\n\nBis wann:\n\nWer zitiert werden darf:",
    )),
    examples: &[
        (
            ("Radio asks about the storm", "Radio fragt nach dem Sturm"),
            2,
            0,
        ),
        (
            ("The new boat has a name", "Das neue Boot hat einen Namen"),
            1,
            1,
        ),
        (
            ("Bring the press list up to date", "Presseverteiler pflegen"),
            0,
            2,
        ),
    ],
};

pub const FILM: Template = Template {
    name: "film",
    types: &[
        kind(("Episode", "Folge"), "bookmark", "#9334e6", 1),
        kind(("Scene", "Szene"), "flag", "#e8710a", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Idea", "Idee"), "todo"),
        (("Being written", "Im Drehbuch"), "progress"),
        (("Being recorded", "In Aufnahme"), "progress"),
        (("Being cut", "Im Schnitt"), "progress"),
        (("Released", "Veröffentlicht"), "done"),
    ],
    questions: Some((
        "What it tells:\n\nWho is in it, where:\n\nLength and place of release:",
        "Was erzählt wird:\n\nWer vorkommt, wo:\n\nLänge und Ort der Veröffentlichung:",
    )),
    examples: &[
        (
            ("One day with the captain", "Ein Tag mit der Kapitänin"),
            2,
            0,
        ),
        (
            ("Sunrise at the lighthouse", "Sonnenaufgang am Leuchtturm"),
            1,
            1,
        ),
        (
            ("Ask for permission to film", "Drehgenehmigung einholen"),
            0,
            2,
        ),
    ],
};

pub const EXPERIMENTS: Template = Template {
    name: "experiments",
    types: &[
        kind(("Experiment", "Versuch"), "rocket_launch", "#9334e6", 1),
        kind(("Insight", "Erkenntnis"), "flag", "#188038", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Guess", "Vermutung"), "todo"),
        (("Being set up", "Wird aufgebaut"), "progress"),
        (("Running", "Läuft"), "progress"),
        (("Being read", "In Auswertung"), "progress"),
        (("Proven", "Bestätigt"), "done"),
        (("Disproven", "Widerlegt"), "done"),
    ],
    questions: Some((
        "We believe that:\n\nWe measure:\n\nWe are right when:",
        "Wir glauben, dass:\n\nWir messen:\n\nWir haben recht, wenn:",
    )),
    examples: &[
        (
            (
                "A bigger sign brings more guests",
                "Ein größeres Schild bringt mehr Gäste",
            ),
            2,
            0,
        ),
        (
            (
                "Most book on the evening before",
                "Die meisten buchen am Vorabend",
            ),
            1,
            1,
        ),
        (
            (
                "Count the guests for two weeks",
                "Zwei Wochen lang Gäste zählen",
            ),
            0,
            2,
        ),
    ],
};

pub const CLUB: Template = Template {
    name: "club",
    types: &[
        kind(("Shift", "Einsatz"), "bookmark", "#188038", 1),
        kind(("Donation", "Spende"), "flag", "#9334e6", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Looking for people", "Sucht Leute"), "todo"),
        (("Filled", "Besetzt"), "progress"),
        (("Under way", "Läuft"), "progress"),
        (("Done", "Erledigt"), "done"),
    ],
    questions: Some((
        "When and where:\n\nHow many are needed:\n\nWhat to bring:",
        "Wann und wo:\n\nWie viele gebraucht werden:\n\nWas mitzubringen ist:",
    )),
    examples: &[
        (
            ("Clean the beach in spring", "Strand im Frühjahr säubern"),
            2,
            0,
        ),
        (("Wood for the clubhouse", "Holz für das Vereinsheim"), 1, 1),
        (("Thank the helpers", "Den Helfenden danken"), 0, 2),
    ],
};

pub const IMPROVEMENTS: Template = Template {
    name: "improvements",
    types: &[
        kind(("Obstacle", "Hindernis"), "bug_report", "#e8710a", 1),
        kind(("Attempt", "Versuch"), "flag", "#188038", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Noticed", "Aufgefallen"), "todo"),
        (("Being tried", "Wird ausprobiert"), "progress"),
        (("Being watched", "Wird beobachtet"), "progress"),
        (("Kept", "Beibehalten"), "done"),
        (("Dropped", "Verworfen"), "done"),
    ],
    questions: Some((
        "What gets in the way:\n\nWhat we try:\n\nHow we notice that it helps:",
        "Was stört:\n\nWas wir versuchen:\n\nWoran wir merken, dass es hilft:",
    )),
    examples: &[
        (
            (
                "Queue at the ticket office",
                "Schlange am Fahrkartenschalter",
            ),
            2,
            0,
        ),
        (
            ("Load the bicycles first", "Fahrräder zuerst verladen"),
            1,
            1,
        ),
        (
            (
                "Ask the crew what annoys them",
                "Mannschaft fragen, was sie stört",
            ),
            0,
            2,
        ),
    ],
};
