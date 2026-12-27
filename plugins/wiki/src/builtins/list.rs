use super::Builtin;

pub const BUILTINS: [Builtin; 24] = [
    builtin!(
        "meeting",
        "meetings",
        "📝",
        ("Besprechung", "Meeting notes"),
        (
            "Themen, Entscheidungen und wer was tut",
            "Agenda, decisions and who does what"
        )
    ),
    builtin!(
        "decision",
        "decisions",
        "⚖️",
        ("Entscheidung", "Decision"),
        (
            "Möglichkeiten abwägen und festhalten, warum",
            "Weigh the options and record why"
        )
    ),
    builtin!(
        "howto",
        "guides",
        "📖",
        ("Anleitung", "How-to guide"),
        (
            "Schritt für Schritt, mit Hilfe bei Problemen",
            "Step by step, with help when it fails"
        )
    ),
    builtin!(
        "plan",
        "planning",
        "🗓️",
        ("Projektplan", "Project plan"),
        (
            "Ziel, Beteiligte, Meilensteine und Risiken",
            "Goal, people, milestones and risks"
        )
    ),
    builtin!(
        "weekly",
        "meetings",
        "📬",
        ("Wochenbericht", "Weekly report"),
        (
            "Erledigt, geplant und was im Weg steht",
            "Done, planned and what is in the way"
        )
    ),
    builtin!(
        "one-to-one",
        "meetings",
        "💬",
        ("Gespräch zu zweit", "One-to-one"),
        (
            "Themen von beiden, Rückmeldung, Vereinbartes",
            "Topics of both, feedback, agreements"
        )
    ),
    builtin!(
        "retrospective",
        "decisions",
        "🔁",
        ("Rückblick", "Retrospective"),
        (
            "Was gut lief, was schwierig war, was wir ändern",
            "What went well, what was hard, what we change"
        )
    ),
    builtin!(
        "requirements",
        "planning",
        "📐",
        ("Anforderungen", "Requirements"),
        (
            "Problem, Ziele, was gebaut wird und was nicht",
            "Problem, goals, what is built and what is not"
        )
    ),
    builtin!(
        "goals",
        "planning",
        "🎯",
        ("Ziele", "Goals"),
        (
            "Woran wir messen, dass es besser wird",
            "How we measure that things get better"
        )
    ),
    builtin!(
        "incident",
        "decisions",
        "🚨",
        ("Störung", "Incident"),
        (
            "Verlauf, Ursache und was sich ändern muss",
            "Timeline, cause and what has to change"
        )
    ),
    builtin!(
        "onboarding",
        "guides",
        "👋",
        ("Einarbeitung", "Onboarding"),
        (
            "Die ersten Tage und Wochen zum Abhaken",
            "The first days and weeks to tick off"
        )
    ),
    builtin!(
        "handover",
        "guides",
        "🤝",
        ("Übergabe", "Handover"),
        (
            "Was läuft, was wiederkommt, wen man kennen muss",
            "What is running, what recurs, who to know"
        )
    ),
    builtin!(
        "ideas",
        "meetings",
        "💡",
        ("Ideen sammeln", "Collecting ideas"),
        (
            "Eine Frage, viele Ideen, drei zum Weiterdenken",
            "One question, many ideas, three to think further"
        )
    ),
    builtin!(
        "interview",
        "meetings",
        "🎙️",
        ("Gespräch mit Kunden", "Customer interview"),
        (
            "Fragen, Gehörtes und was wir daraus lernen",
            "Questions, what was said and what we learn"
        )
    ),
    builtin!(
        "roadmap",
        "planning",
        "🧭",
        ("Fahrplan", "Roadmap"),
        (
            "Was jetzt kommt, was danach und was später",
            "What comes now, next and later"
        )
    ),
    builtin!(
        "launch",
        "planning",
        "🚀",
        ("Start vorbereiten", "Launch checklist"),
        (
            "Vor dem Start, am Tag selbst und danach",
            "Before the launch, on the day and after"
        )
    ),
    builtin!(
        "event",
        "planning",
        "🎪",
        ("Veranstaltung", "Event"),
        (
            "Ablauf, Aufgaben, Kosten und Anreise",
            "Schedule, tasks, costs and how to get there"
        )
    ),
    builtin!(
        "campaign",
        "planning",
        "📣",
        ("Kampagne", "Campaign"),
        (
            "Wen wir erreichen wollen, womit und wann",
            "Whom we want to reach, with what and when"
        )
    ),
    builtin!(
        "comparison",
        "decisions",
        "🔍",
        ("Anbieter vergleichen", "Comparing suppliers"),
        (
            "Was wir brauchen, wer es bietet und was es kostet",
            "What we need, who offers it and what it costs"
        )
    ),
    builtin!(
        "experiment",
        "decisions",
        "🧪",
        ("Versuch", "Experiment"),
        (
            "Vermutung, Versuch, Ergebnis und was wir tun",
            "Guess, test, result and what we do"
        )
    ),
    builtin!(
        "process",
        "guides",
        "⚙️",
        ("Ablauf", "Process"),
        (
            "Wer wann was tut, vom Anlass bis zum Ergebnis",
            "Who does what when, from start to result"
        )
    ),
    builtin!(
        "policy",
        "guides",
        "📜",
        ("Regelung", "Policy"),
        (
            "Was gilt, für wen, seit wann und warum",
            "What applies, to whom, since when and why"
        )
    ),
    builtin!(
        "team",
        "guides",
        "🧑‍🤝‍🧑",
        ("Unser Team", "Our team"),
        (
            "Wofür wir da sind, wer wir sind, wie man uns erreicht",
            "What we are here for, who we are, how to reach us"
        )
    ),
    builtin!(
        "faq",
        "guides",
        "❓",
        ("Fragen und Antworten", "Questions and answers"),
        (
            "Was oft gefragt wird, kurz beantwortet",
            "What is asked often, answered briefly"
        )
    ),
];
