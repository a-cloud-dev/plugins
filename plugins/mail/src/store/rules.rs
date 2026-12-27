use acloud::prelude::*;

use super::tables::{NewRule, Rule};
use crate::mime::Envelope;

pub struct Fate {
    pub folder: Option<i64>,
    pub seen: bool,
    pub flagged: bool,
}

pub fn rules(person: &str) -> Result<Vec<Rule>> {
    Rule::query()
        .filter(Rule::PERSON.eq(person.to_owned()))
        .order_by("id")
        .all()
}

pub fn set_rules(person: &str, rules: Vec<NewRule>) -> Result<()> {
    for rule in self::rules(person)? {
        Rule::delete(rule.id)?;
    }
    if !rules.is_empty() {
        Rule::insert_all(rules)?;
    }
    Ok(())
}

fn fits(rule: &Rule, envelope: &Envelope) -> bool {
    let wanted = rule.contains.to_lowercase();
    let people = match rule.look.as_str() {
        "from" => vec![&envelope.from],
        "to" => vec![&envelope.to, &envelope.cc],
        _ => return envelope.subject.to_lowercase().contains(&wanted),
    };
    people.into_iter().flatten().any(|one| {
        let whole = format!("{} <{}>", one.name, one.address);
        whole.to_lowercase().contains(&wanted)
    })
}

pub fn fate(person: &str, envelope: &Envelope) -> Result<Fate> {
    let mut fate = Fate {
        folder: None,
        seen: false,
        flagged: false,
    };
    let all = rules(person)?;
    for rule in all
        .iter()
        .filter(|rule| rule.enabled && fits(rule, envelope))
    {
        match rule.act.as_str() {
            "move" => fate.folder = fate.folder.or(rule.target),
            "read" => fate.seen = true,
            _ => fate.flagged = true,
        }
    }
    Ok(fate)
}
