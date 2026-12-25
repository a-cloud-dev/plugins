use super::{PART, Template, WORK, kind};

pub const LEAVING: Template = Template {
    name: "leaving",
    types: &[
        kind(("Farewell", "Austritt"), "bookmark", "#9334e6", 1),
        kind(("Handover", "Übergabe"), "checklist", "#129eaf", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("To do", "Offen"), "todo"),
        (("Being handed over", "In Übergabe"), "progress"),
        (("Being checked", "In Prüfung"), "progress"),
        (("Done", "Erledigt"), "done"),
    ],
    questions: Some((
        "Last day:\n\nWho takes over what:\n\nWhat comes back:",
        "Letzter Tag:\n\nWer was übernimmt:\n\nWas zurückkommt:",
    )),
    examples: &[
        (
            (
                "The mate goes into retirement",
                "Der Steuermann geht in Rente",
            ),
            2,
            0,
        ),
        (("Hand over the logbooks", "Logbücher übergeben"), 1, 1),
        (("Write the reference", "Zeugnis schreiben"), 0, 2),
    ],
};

pub const TRAVEL: Template = Template {
    name: "travel",
    types: &[
        kind(("Trip", "Reise"), "rocket_launch", "#1a73e8", 1),
        kind(("Booking", "Buchung"), "bookmark", "#129eaf", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Asked for", "Beantragt"), "todo"),
        (("Approved", "Genehmigt"), "progress"),
        (("Booked", "Gebucht"), "progress"),
        (("On the way", "Unterwegs"), "progress"),
        (("Settled", "Abgerechnet"), "done"),
    ],
    questions: Some((
        "Where, when, what for:\n\nExpected cost:\n\nWhat has to be booked:",
        "Wohin, wann, wozu:\n\nErwartete Kosten:\n\nWas zu buchen ist:",
    )),
    examples: &[
        (("Boat fair in the south", "Bootsmesse im Süden"), 2, 0),
        (
            ("Night train there and back", "Nachtzug hin und zurück"),
            1,
            1,
        ),
        (("Hand in the receipts", "Belege einreichen"), 0, 2),
    ],
};

pub const RELOCATION: Template = Template {
    name: "relocation",
    types: &[
        kind(("Room", "Raum"), "bookmark", "#e8710a", 1),
        kind(("Contract", "Vertrag"), "flag", "#9334e6", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Open", "Offen"), "todo"),
        (("Ordered", "Beauftragt"), "progress"),
        (("In progress", "In Arbeit"), "progress"),
        (("In its place", "Am Platz"), "done"),
    ],
    questions: Some((
        "From where to where:\n\nWho helps:\n\nWhat has to work on the first day:",
        "Von wo nach wo:\n\nWer hilft:\n\nWas am ersten Tag laufen muss:",
    )),
    examples: &[
        (
            (
                "The ticket office moves to the pier",
                "Der Fahrkartenschalter zieht an den Steg",
            ),
            2,
            0,
        ),
        (
            (
                "End the lease of the old store",
                "Mietvertrag des alten Lagers kündigen",
            ),
            1,
            1,
        ),
        (("Label the boxes", "Kisten beschriften"), 0, 2),
    ],
};

pub const MEETINGS: Template = Template {
    name: "meetings",
    types: &[
        kind(("Topic", "Thema"), "bookmark", "#1a73e8", 1),
        kind(("Decision", "Beschluss"), "flag", "#188038", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("For the next time", "Für das nächste Mal"), "todo"),
        (("Being discussed", "In Beratung"), "progress"),
        (("Being done", "In Umsetzung"), "progress"),
        (("Closed", "Abgeschlossen"), "done"),
    ],
    questions: Some((
        "What it is about:\n\nWhat has to be decided:\n\nWhat was decided:",
        "Worum es geht:\n\nWas zu entscheiden ist:\n\nWas beschlossen wurde:",
    )),
    examples: &[
        (("Winter timetable", "Winterfahrplan"), 2, 0),
        (
            ("We buy the second boat", "Wir kaufen das zweite Boot"),
            1,
            1,
        ),
        (("Send round the minutes", "Protokoll verschicken"), 0, 2),
    ],
};

pub const LESSONS: Template = Template {
    name: "lessons",
    types: &[
        kind(("Lesson", "Stunde"), "bookmark", "#129eaf", 1),
        kind(("Exam", "Prüfung"), "checklist", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Planned", "Geplant"), "todo"),
        (("Being prepared", "In Vorbereitung"), "progress"),
        (("Ready", "Bereit"), "progress"),
        (("Held", "Gehalten"), "done"),
    ],
    questions: Some((
        "What everybody can do afterwards:\n\nMaterial:\n\nHow it went:",
        "Was danach alle können:\n\nMaterial:\n\nWie es lief:",
    )),
    examples: &[
        (("Knots for beginners", "Knoten für Anfänger"), 2, 0),
        (
            ("Radio licence, trial exam", "Funkschein, Probeprüfung"),
            1,
            1,
        ),
        (("Copy the worksheets", "Arbeitsblätter kopieren"), 0, 2),
    ],
};
