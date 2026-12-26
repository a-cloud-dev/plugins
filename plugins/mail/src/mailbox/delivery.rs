use acloud::prelude::*;

use super::person;
use crate::store;
pub use crate::store::tables::Absence;
use crate::store::tables::NewRule;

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

fn read(rule: store::tables::Rule) -> Option<Rule> {
    Some(Rule {
        look: match rule.look.as_str() {
            "from" => Look::From,
            "to" => Look::To,
            _ => Look::Subject,
        },
        contains: rule.contains,
        act: match rule.act.as_str() {
            "move" => Act::Move(rule.target?.to_string()),
            "read" => Act::Read,
            _ => Act::Star,
        },
        enabled: rule.enabled,
    })
}

pub fn rules() -> Result<Vec<Rule>> {
    let found = store::rules(&person()?)?;
    Ok(found.into_iter().filter_map(read).collect())
}

pub fn set_rules(rules: &[Rule]) -> Result<()> {
    let person = person()?;
    let rules = rules.iter().map(|rule| {
        let (act, target) = match &rule.act {
            Act::Move(folder) => ("move", Some(super::number(folder)?)),
            Act::Read => ("read", None),
            Act::Star => ("star", None),
        };
        let look = match rule.look {
            Look::From => "from",
            Look::To => "to",
            Look::Subject => "subject",
        };
        Ok(NewRule {
            person: person.clone(),
            look: look.to_owned(),
            contains: rule.contains.clone(),
            act: act.to_owned(),
            target,
            enabled: rule.enabled,
        })
    });
    let rules = rules.collect::<Result<Vec<NewRule>>>()?;
    store::set_rules(&person, rules)
}

pub fn absence() -> Result<Absence> {
    store::absence(&person()?)
}

pub fn set_absence(absence: &Absence) -> Result<()> {
    store::set_absence(&person()?, absence)
}

pub fn signature() -> Result<String> {
    store::signature(&person()?)
}

pub fn set_signature(text: &str) -> Result<()> {
    store::set_signature(&person()?, text)
}
