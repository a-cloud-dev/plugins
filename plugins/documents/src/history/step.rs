use acloud::prelude::*;

use super::state::{Own, Snapshot};
use crate::own::Sort;

#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum What {
    Sender,
    Kind,
    Date,
    Amount,
    Number,
    Archive,
    Tags,
    Own,
    Due,
    Done,
    Sure,
    Away,
}

#[data]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    pub what: What,
    pub name: Option<String>,
    pub sort: Option<Sort>,
    pub was: Vec<String>,
    pub now: Vec<String>,
}

fn step(what: What, was: Vec<String>, now: Vec<String>) -> Option<Step> {
    (was != now).then_some(Step {
        what,
        name: None,
        sort: None,
        was,
        now,
    })
}

fn one(what: What, was: Option<&String>, now: Option<&String>) -> Option<Step> {
    let list = |text: Option<&String>| {
        let text = text.filter(|text| !text.is_empty());
        text.cloned().into_iter().collect()
    };
    step(what, list(was), list(now))
}

fn switched(what: What, was: bool, now: bool) -> Option<Step> {
    let list = |is_on: bool| is_on.then(|| "yes".to_owned()).into_iter().collect();
    step(what, list(was), list(now))
}

fn money(state: &Snapshot) -> Option<String> {
    let cents = state.cents?;
    let sign = if cents < 0 { "-" } else { "" };
    let cents = cents.unsigned_abs();
    let currency = state.currency.as_deref().unwrap_or_default();
    Some(
        format!("{sign}{}.{:02} {currency}", cents / 100, cents % 100)
            .trim_end()
            .to_owned(),
    )
}

fn without(all: &[String], others: &[String]) -> Vec<String> {
    let left = all.iter().filter(|one| !others.contains(one));
    left.cloned().collect()
}

fn owns(was: &[Own], now: &[Own]) -> Vec<Step> {
    let find = |all: &[Own], id: i64| all.iter().find(|one| one.id == id).cloned();
    let gone = was
        .iter()
        .filter(|one| find(now, one.id).is_none())
        .map(|one| (Some(one.clone()), None));
    let here = now.iter().map(|one| (find(was, one.id), Some(one.clone())));
    here.chain(gone)
        .filter_map(|(was, now)| {
            let field = now.clone().or_else(|| was.clone())?;
            let text = |one: Option<Own>| one.map(|one| one.text);
            let step = one(What::Own, text(was).as_ref(), text(now).as_ref())?;
            Some(Step {
                name: Some(field.name),
                sort: Some(field.sort),
                ..step
            })
        })
        .collect()
}

pub fn steps(was: &Snapshot, now: &Snapshot) -> Vec<Step> {
    let number = |state: &Snapshot| state.archived.map(|number| number.to_string());
    let tags = step(
        What::Tags,
        without(&was.tags, &now.tags),
        without(&now.tags, &was.tags),
    );
    let mut steps: Vec<Step> = [
        one(What::Sender, was.sender.as_ref(), now.sender.as_ref()),
        one(What::Kind, was.kind.as_ref(), now.kind.as_ref()),
        one(What::Date, was.date.as_ref(), now.date.as_ref()),
        one(What::Amount, money(was).as_ref(), money(now).as_ref()),
        one(What::Number, was.number.as_ref(), now.number.as_ref()),
        one(What::Archive, number(was).as_ref(), number(now).as_ref()),
        tags,
        one(What::Due, was.due.as_ref(), now.due.as_ref()),
        switched(What::Done, was.is_done, now.is_done),
        switched(What::Sure, was.is_sure, now.is_sure),
        switched(What::Away, was.is_away, now.is_away),
    ]
    .into_iter()
    .flatten()
    .collect();
    steps.extend(owns(&was.own, &now.own));
    steps
}

#[cfg(test)]
mod tests {
    use super::super::state::Snapshot;
    use super::{What, steps};

    fn state(sender: &str, tags: &[&str], cents: Option<i64>) -> Snapshot {
        Snapshot {
            sender: Some(sender.to_owned()),
            tags: tags.iter().map(|tag| (*tag).to_owned()).collect(),
            cents,
            currency: Some("EUR".to_owned()),
            ..Snapshot::default()
        }
    }

    #[test]
    fn only_what_differs_is_a_step() {
        let was = state("Hafenwerk", &["Auto", "Steuer"], None);
        let now = state("Hafenwerk", &["Haus", "Steuer"], Some(-1_205));
        let found = steps(&was, &now);

        assert!(steps(&was, &was).is_empty());
        assert_eq!(found[0].what, What::Amount);
        assert_eq!(found[0].now, ["-12.05 EUR"]);
        assert_eq!(found[1].what, What::Tags);
        assert_eq!(
            (&found[1].was[0], &found[1].now[0]),
            (&"Auto".into(), &"Haus".into())
        );
        assert_eq!(found.len(), 2);
    }
}
