use acloud::mail::{self, Action, RuleField};
use acloud::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    From,
    To,
    Subject,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Act {
    Move(String),
    Read,
    Star,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Rule {
    pub look: Look,
    pub contains: String,
    pub act: Act,
    pub enabled: bool,
}

pub fn rules() -> Result<Vec<Rule>> {
    let found = mail::rules()?.into_iter().filter_map(|rule| {
        Some(Rule {
            look: match rule.field {
                RuleField::Sender => Look::From,
                RuleField::Recipient => Look::To,
                RuleField::Subject => Look::Subject,
                _ => return None,
            },
            contains: rule.contains,
            act: match rule.action {
                Action::MoveTo(folder) => Act::Move(folder),
                Action::MarkRead => Act::Read,
                Action::Star => Act::Star,
                _ => return None,
            },
            enabled: rule.enabled,
        })
    });
    Ok(found.collect())
}

pub fn set_rules(rules: &[Rule]) -> Result<()> {
    let rules: Vec<mail::Rule> = rules
        .iter()
        .map(|rule| mail::Rule {
            field: match rule.look {
                Look::From => RuleField::Sender,
                Look::To => RuleField::Recipient,
                Look::Subject => RuleField::Subject,
            },
            contains: rule.contains.clone(),
            action: match &rule.act {
                Act::Move(folder) => Action::MoveTo(folder.clone()),
                Act::Read => Action::MarkRead,
                Act::Star => Action::Star,
            },
            enabled: rule.enabled,
        })
        .collect();
    mail::set_rules(&rules)
}

#[data]
#[derive(Clone, Default)]
pub struct Absence {
    pub enabled: bool,
    pub subject: String,
    pub text: String,
    pub start: Option<Timestamp>,
    pub end: Option<Timestamp>,
}

pub fn absence() -> Result<Absence> {
    let found = mail::vacation()?;
    Ok(Absence {
        enabled: found.enabled,
        subject: found.subject,
        text: found.text,
        start: found.start,
        end: found.end,
    })
}

pub fn set_absence(absence: &Absence) -> Result<()> {
    mail::set_vacation(&mail::Vacation {
        enabled: absence.enabled,
        subject: absence.subject.clone(),
        text: absence.text.clone(),
        start: absence.start,
        end: absence.end,
    })
}

pub fn signature() -> Result<String> {
    mail::signature()
}

pub fn set_signature(text: &str) -> Result<()> {
    mail::set_signature(text)
}
