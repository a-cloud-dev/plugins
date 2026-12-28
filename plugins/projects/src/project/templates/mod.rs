mod building;
mod care;
mod law;
mod money;
mod office;
mod outward;
mod paths;
mod people;
mod plans;
mod public;
mod service;
mod stage;
mod supply;
mod teams;
mod voice;
mod works;

pub type Words = (&'static str, &'static str);

pub struct TypeSeed {
    pub name: Words,
    pub icon: &'static str,
    pub color: &'static str,
    pub level: i32,
}

pub type Example = (Words, usize, usize);

pub struct Template {
    pub name: &'static str,
    pub types: &'static [TypeSeed],
    pub statuses: &'static [(Words, &'static str)],
    pub questions: Option<Words>,
    pub examples: &'static [Example],
}

const fn kind(name: Words, icon: &'static str, color: &'static str, level: i32) -> TypeSeed {
    TypeSeed {
        name,
        icon,
        color,
        level,
    }
}

const EPIC: TypeSeed = kind(("Epic", "Epic"), "bolt", "#9334e6", 0);
const STORY: TypeSeed = kind(("Story", "Story"), "bookmark", "#188038", 1);
const BUG: TypeSeed = kind(("Bug", "Fehler"), "bug_report", "#d93025", 1);
const WORK: TypeSeed = kind(("Task", "Aufgabe"), "task_alt", "#1a73e8", 1);
const PART: TypeSeed = kind(
    ("Subtask", "Teilaufgabe"),
    "subdirectory_arrow_right",
    "#5f6368",
    2,
);

const fn software(name: &'static str) -> Template {
    Template {
        name,
        types: &[EPIC, STORY, WORK, BUG, PART],
        statuses: &[
            (("To Do", "Offen"), "todo"),
            (("In Progress", "In Arbeit"), "progress"),
            (("In Review", "Prüfung"), "progress"),
            (("Done", "Erledigt"), "done"),
        ],
        questions: None,
        examples: &[],
    }
}

pub const ALL: [&Template; 73] = [
    &software("scrum"),
    &software("kanban"),
    &teams::BUGS,
    &teams::TASKS,
    &outward::MARKETING,
    &outward::CONTENT,
    &teams::EVENTS,
    &office::HIRING,
    &teams::ONBOARDING,
    &outward::SALES,
    &office::PURCHASING,
    &outward::DESIGN,
    &teams::REQUESTS,
    &teams::APPROVALS,
    &office::IDEAS,
    &plans::MILESTONES,
    &plans::LAUNCH,
    &plans::RISKS,
    &plans::RESEARCH,
    &care::INCIDENTS,
    &care::COMPLAINTS,
    &care::CONTRACTS,
    &care::CLOSING,
    &supply::ORDERS,
    &supply::TENDERS,
    &supply::GRANTS,
    &supply::MAINTENANCE,
    &supply::STOCK,
    &voice::TRANSLATIONS,
    &voice::NEWSLETTERS,
    &voice::WEBSITE,
    &voice::POLICIES,
    &voice::TRAINING,
    &building::CONSTRUCTION,
    &building::SNAGS,
    &building::TESTING,
    &building::REQUIREMENTS,
    &money::EXPENSES,
    &money::BUDGET,
    &money::APPRAISALS,
    &money::RIGHTS,
    &stage::SOCIAL,
    &stage::RUNDOWN,
    &stage::AUDIT,
    &stage::PERSONAL,
    &service::FEEDBACK,
    &service::CUSTOMERS,
    &service::CHANGES,
    &service::ACCESS,
    &service::MOVING,
    &law::SECURITY,
    &law::PRIVACY,
    &law::CASES,
    &law::SUPPLIERS,
    &law::INVOICES,
    &people::LEAVING,
    &people::TRAVEL,
    &people::RELOCATION,
    &people::MEETINGS,
    &people::LESSONS,
    &public::PRESS,
    &public::FILM,
    &public::EXPERIMENTS,
    &public::CLUB,
    &public::IMPROVEMENTS,
    &works::PRODUCTION,
    &works::INSPECTIONS,
    &works::RETURNS,
    &works::DELIVERY,
    &paths::STRATEGY,
    &paths::PARTNERS,
    &paths::ABSENCES,
    &paths::DONATIONS,
];

pub fn of(name: &str) -> Option<&'static Template> {
    ALL.into_iter().find(|template| template.name == name)
}

pub fn type_words(english: &'static str) -> Words {
    let seeds = ALL.iter().flat_map(|template| template.types);
    let mut words = seeds.map(|seed| seed.name);
    let found = words.find(|words| words.0 == english);
    found.unwrap_or((english, english))
}
