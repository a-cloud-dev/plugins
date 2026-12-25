use super::{PART, Template, WORK, kind};

pub const PRODUCTION: Template = Template {
    name: "production",
    types: &[
        kind(("Job", "Fertigungsauftrag"), "bookmark", "#e8710a", 1),
        kind(("Defect", "Mangel"), "bug_report", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Planned", "Geplant"), "todo"),
        (("Material ready", "Material bereit"), "progress"),
        (("Being made", "In Fertigung"), "progress"),
        (("Being checked", "In Prüfung"), "progress"),
        (("Finished", "Fertig"), "done"),
    ],
    questions: Some((
        "What and how many:\n\nParts and machine:\n\nFinished by:",
        "Was und wie viele:\n\nTeile und Maschine:\n\nFertig bis:",
    )),
    examples: &[
        (("Forty new oars", "Vierzig neue Ruder"), 2, 0),
        (("The varnish has bubbles", "Der Lack wirft Blasen"), 1, 1),
        (("Sharpen the saw blades", "Sägeblätter schärfen"), 0, 2),
    ],
};

pub const INSPECTIONS: Template = Template {
    name: "inspections",
    types: &[
        kind(("Inspection", "Prüfung"), "checklist", "#129eaf", 1),
        kind(("Deviation", "Abweichung"), "bug_report", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Due", "Fällig"), "todo"),
        (("Being measured", "In Messung"), "progress"),
        (("Being corrected", "Wird korrigiert"), "progress"),
        (("Passed", "Bestanden"), "done"),
    ],
    questions: Some((
        "What is measured:\n\nLimit:\n\nMeasured value:",
        "Was gemessen wird:\n\nGrenzwert:\n\nGemessener Wert:",
    )),
    examples: &[
        (
            ("Pressure of the fire pump", "Druck der Feuerlöschpumpe"),
            2,
            0,
        ),
        (
            ("The cold store is too warm", "Der Kühlraum ist zu warm"),
            1,
            1,
        ),
        (("Have the scales calibrated", "Waage eichen lassen"), 0, 2),
    ],
};

pub const RETURNS: Template = Template {
    name: "returns",
    types: &[
        kind(("Return", "Rücksendung"), "bookmark", "#e8710a", 1),
        kind(("Damage", "Schaden"), "bug_report", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Announced", "Angekündigt"), "todo"),
        (("Arrived", "Eingetroffen"), "progress"),
        (("Being checked", "In Prüfung"), "progress"),
        (("Refunded", "Erstattet"), "done"),
        (("Replaced", "Ersetzt"), "done"),
        (("Refused", "Abgelehnt"), "done"),
    ],
    questions: Some((
        "Order and article:\n\nReason:\n\nMoney back or a new one:",
        "Bestellung und Artikel:\n\nGrund:\n\nGeld zurück oder Ersatz:",
    )),
    examples: &[
        (
            (
                "Rain jacket in the wrong size",
                "Regenjacke in falscher Größe",
            ),
            2,
            0,
        ),
        (
            ("The lantern arrived broken", "Laterne kam zerbrochen an"),
            1,
            1,
        ),
        (
            ("Order return labels", "Rücksendeetiketten bestellen"),
            0,
            2,
        ),
    ],
};

pub const DELIVERY: Template = Template {
    name: "delivery",
    types: &[
        kind(("Delivery", "Auslieferung"), "rocket_launch", "#1a73e8", 1),
        kind(("Fault", "Störung"), "bug_report", "#d93025", 1),
        WORK,
        PART,
    ],
    statuses: &[
        (("Waiting", "Wartet"), "todo"),
        (("Being built", "Wird gebaut"), "progress"),
        (("On the test system", "Auf dem Testsystem"), "progress"),
        (("Live", "Ausgeliefert"), "done"),
        (("Taken back", "Zurückgenommen"), "done"),
    ],
    questions: Some((
        "What is delivered:\n\nHow it is watched:\n\nHow to go back:",
        "Was ausgeliefert wird:\n\nWoran man sieht, dass es läuft:\n\nWie man zurückgeht:",
    )),
    examples: &[
        (
            (
                "Timetable 2.4 for all harbours",
                "Fahrplan 2.4 für alle Häfen",
            ),
            2,
            0,
        ),
        (
            (
                "The nightly build stops",
                "Der nächtliche Bau bleibt stehen",
            ),
            1,
            1,
        ),
        (("Renew the certificate", "Zertifikat erneuern"), 0, 2),
    ],
};
