use acloud::prelude::*;

use crate::forwarding;
use crate::language::refuse;
use crate::mailbox::{self, Act, Folders, Kind, Look, Rule};
use crate::search::{Expr, Term, parse};
pub use crate::tables::Filter;
use crate::tables::NewFilter;

const MOST: usize = 100;
const MOST_RULES: usize = 100;

#[data]
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Conditions {
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub to: String,
    #[serde(default)]
    pub subject: String,
    #[serde(default)]
    pub words: String,
    #[serde(default)]
    pub without: String,
    #[serde(default)]
    pub files: bool,
    #[serde(default)]
    pub larger: Option<u32>,
}

#[data]
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Actions {
    #[serde(default)]
    pub archive: bool,
    #[serde(default)]
    pub read: bool,
    #[serde(default)]
    pub star: bool,
    #[serde(default)]
    pub trash: bool,
    #[serde(default)]
    pub spam: bool,
    #[serde(default)]
    pub never_spam: bool,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub forward: String,
}

#[data]
pub struct FilterRow {
    pub id: Id,
    pub conditions: Conditions,
    pub actions: Actions,
    pub enabled: bool,
    pub query: String,
    pub at_once: bool,
}

#[data]
pub struct FilterInput {
    pub conditions: Conditions,
    pub actions: Actions,
    #[serde(default)]
    pub enabled: bool,
}

impl Conditions {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    pub fn query(&self) -> String {
        let mut parts = Vec::new();
        let fields = [
            ("from", &self.from),
            ("to", &self.to),
            ("subject", &self.subject),
        ];
        for (name, value) in fields {
            if !value.trim().is_empty() {
                parts.push(format!("{name}:({})", value.trim()));
            }
        }
        if !self.words.trim().is_empty() {
            parts.push(self.words.trim().to_owned());
        }
        if !self.without.trim().is_empty() {
            parts.push(format!("-{{{}}}", self.without.trim()));
        }
        if self.files {
            parts.push("has:attachment".to_owned());
        }
        if let Some(larger) = self.larger {
            parts.push(format!("larger:{larger}m"));
        }
        parts.join(" ")
    }

    fn simple(&self) -> Option<(Look, String)> {
        let Expr::All(parts) = parse(&self.query()) else {
            return None;
        };
        let [Expr::All(inner)] = parts.as_slice() else {
            return None;
        };
        match inner.as_slice() {
            [Expr::Is(Term::From(text))] => Some((Look::From, text.clone())),
            [Expr::Is(Term::To(text))] => Some((Look::To, text.clone())),
            [Expr::Is(Term::Subject(text))] => Some((Look::Subject, text.clone())),
            _ => None,
        }
    }
}

impl Actions {
    fn target(&self, folders: &Folders) -> Option<String> {
        let kind = match self {
            _ if self.trash => Kind::Trash,
            _ if self.spam => Kind::Spam,
            _ if !self.folder.is_empty() => return Some(self.folder.clone()),
            _ if self.archive => Kind::Archive,
            _ => return None,
        };
        folders.of(kind).ok().map(str::to_owned)
    }

    fn acts(&self, folders: &Folders) -> Vec<Act> {
        let mut acts: Vec<Act> = self.target(folders).into_iter().map(Act::Move).collect();
        if self.read {
            acts.push(Act::Read);
        }
        if self.star {
            acts.push(Act::Star);
        }
        acts
    }

    pub fn deeds(&self) -> Vec<(&'static str, String)> {
        let mut deeds = Vec::new();
        for label in &self.labels {
            deeds.push(("label", format!("+{label}")));
        }
        let flags = [
            (self.read, "read"),
            (self.star, "star"),
            (self.never_spam, "inbox"),
        ];
        deeds.extend(
            flags
                .iter()
                .filter(|one| one.0)
                .map(|one| (one.1, String::new())),
        );
        if self.trash {
            deeds.push(("trash", String::new()));
        } else if self.spam {
            deeds.push(("spam", String::new()));
        } else if !self.folder.is_empty() {
            deeds.push(("move", self.folder.clone()));
        } else if self.archive {
            deeds.push(("archive", String::new()));
        }
        deeds
    }
}

fn is_at_once(conditions: &Conditions, actions: &Actions) -> bool {
    conditions.simple().is_some()
        && actions.labels.is_empty()
        && !actions.never_spam
        && actions.forward.is_empty()
}

pub fn own(person: &str) -> Result<Vec<Filter>> {
    Filter::query()
        .filter(Filter::PERSON.eq(person.to_owned()))
        .order_by(Filter::ID)
        .all()
}

pub fn needs_sorting(filter: &Filter) -> bool {
    filter.enabled && !is_at_once(&filter.conditions.0, &filter.actions.0)
}

fn adopted(person: &str, folders: &Folders) -> Result<Vec<Filter>> {
    let mut made = Vec::new();
    for rule in mailbox::rules()? {
        let mut conditions = Conditions::default();
        match rule.look {
            Look::From => conditions.from = quoted(&rule.contains),
            Look::To => conditions.to = quoted(&rule.contains),
            Look::Subject => conditions.subject = quoted(&rule.contains),
        }
        let mut actions = Actions::default();
        match rule.act {
            Act::Read => actions.read = true,
            Act::Star => actions.star = true,
            Act::Move(folder) => match folders.get(&folder).map(|folder| folder.kind) {
                Some(Kind::Archive) => actions.archive = true,
                Some(Kind::Trash) => actions.trash = true,
                Some(Kind::Spam) => actions.spam = true,
                _ => actions.folder = folder,
            },
        }
        made.push(Filter::insert(NewFilter {
            person: person.to_owned(),
            conditions: Json(conditions),
            actions: Json(actions),
            enabled: rule.enabled,
            made_at: Timestamp::now(),
        })?);
    }
    Ok(made)
}

pub fn quoted(text: &str) -> String {
    let plain = text.trim().replace('"', "");
    let is_word = !plain.contains(|c: char| c.is_whitespace() || "(){}:".contains(c));
    if is_word {
        plain
    } else {
        format!("\"{plain}\"")
    }
}

pub fn all(person: &str, folders: &Folders) -> Result<Vec<FilterRow>> {
    let mut found = own(person)?;
    if found.is_empty() {
        found = adopted(person, folders)?;
    }
    let rows = found.into_iter().map(|filter| FilterRow {
        id: filter.id,
        query: filter.conditions.0.query(),
        at_once: is_at_once(&filter.conditions.0, &filter.actions.0),
        conditions: filter.conditions.0,
        actions: filter.actions.0,
        enabled: filter.enabled,
    });
    Ok(rows.collect())
}

fn compiled(person: &str, folders: &Folders) -> Result<Vec<Rule>> {
    let mut rules = Vec::new();
    for filter in own(person)? {
        let Some((look, contains)) = filter.conditions.0.simple() else {
            continue;
        };
        for act in filter.actions.0.acts(folders) {
            rules.push(Rule {
                look,
                contains: contains.clone(),
                act,
                enabled: filter.enabled,
            });
        }
    }
    if rules.len() > MOST_RULES {
        return Err(refuse(
            "There is no room for more filters.",
            "Es ist kein Platz für weitere Filter.",
        ));
    }
    Ok(rules)
}

fn apply_rules(person: &str, folders: &Folders) -> Result<()> {
    let rules = compiled(person, folders)?;
    mailbox::set_rules(&rules)
}

fn check(person: &str, input: &FilterInput, folders: &Folders) -> Result<()> {
    if input.conditions.is_empty() {
        return Err(refuse(
            "Say which mail this filter is for.",
            "Sag, für welche E-Mails dieser Filter ist.",
        ));
    }
    if input.actions == Actions::default() {
        return Err(refuse(
            "Choose what the filter does.",
            "Wähle, was der Filter tut.",
        ));
    }
    let conditions = &input.conditions;
    let texts = [
        &conditions.from,
        &conditions.to,
        &conditions.subject,
        &conditions.words,
        &conditions.without,
    ];
    if texts.iter().any(|text| text.len() > 200) {
        return Err(refuse(
            "A condition has 200 characters at most.",
            "Eine Bedingung hat höchstens 200 Zeichen.",
        ));
    }
    let forward = &input.actions.forward;
    if !forward.is_empty() && !forwarding::confirmed(person)?.contains(forward) {
        return Err(refuse(
            "This address has not agreed yet that mail is forwarded to it.",
            "Diese Adresse hat dem Weiterleiten noch nicht zugestimmt.",
        ));
    }
    let folder = &input.actions.folder;
    if !folder.is_empty() && folders.get(folder).is_none() {
        return Err(Error::not_found());
    }
    Ok(())
}

pub fn create(person: &str, folders: &Folders, input: FilterInput) -> Result<Id> {
    check(person, &input, folders)?;
    if all(person, folders)?.len() >= MOST {
        return Err(refuse(
            "There is no room for more filters.",
            "Es ist kein Platz für weitere Filter.",
        ));
    }
    let made = Filter::insert(NewFilter {
        person: person.to_owned(),
        conditions: Json(input.conditions),
        actions: Json(input.actions),
        enabled: true,
        made_at: Timestamp::now(),
    })?;
    apply_rules(person, folders)?;
    Ok(made.id)
}

pub fn get(person: &str, id: Id) -> Result<Filter> {
    let found = Filter::find(id)?.filter(|filter| filter.person == person);
    found.ok_or_else(Error::not_found)
}

pub fn change(person: &str, folders: &Folders, id: Id, input: FilterInput) -> Result<()> {
    let filter = get(person, id)?;
    check(person, &input, folders)?;
    Filter {
        conditions: Json(input.conditions),
        actions: Json(input.actions),
        enabled: input.enabled,
        ..filter
    }
    .update()?;
    apply_rules(person, folders)
}

pub fn delete(person: &str, folders: &Folders, id: Id) -> Result<()> {
    Filter::delete(get(person, id)?.id)?;
    apply_rules(person, folders)
}

pub fn is_blocked(filter: &Filter, address: &str) -> bool {
    let only_spam = Actions {
        spam: true,
        ..Actions::default()
    };
    filter.actions.0 == only_spam && filter.conditions.0.from.eq_ignore_ascii_case(address)
}

pub fn block(person: &str, folders: &Folders, address: &str, on: bool) -> Result<()> {
    let held = own(person)?;
    let held = held.iter().find(|filter| is_blocked(filter, address));
    match (held, on) {
        (Some(filter), false) => delete(person, folders, filter.id),
        (None, true) => {
            let conditions = Conditions {
                from: address.to_lowercase(),
                ..Conditions::default()
            };
            let actions = Actions {
                spam: true,
                ..Actions::default()
            };
            let input = FilterInput {
                conditions,
                actions,
                enabled: true,
            };
            create(person, folders, input).map(|_| ())
        }
        _ => Ok(()),
    }
}
