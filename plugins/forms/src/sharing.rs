use acloud::directory::{self, PartyKind};
use acloud::prelude::*;
use acloud::sharing::{self, Grantee, Resource, Share};

use crate::editing::locked;
use crate::language::refuse;
use crate::rights;
use crate::tables::{Form, Results, Sheet};

const SUGGESTED: u32 = 20;
const MOST_NAME: usize = 200;

#[data]
#[derive(Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Fill,
    View,
    Answers,
    Edit,
    Both,
}

#[data]
#[derive(Clone)]
pub struct Who {
    pub id: String,
    pub name: String,
    pub group: bool,
}

#[data]
pub struct Entry {
    pub who: Who,
    pub role: Role,
}

#[data]
pub struct Shared {
    pub wide: bool,
    pub fill: Vec<Entry>,
    pub team: Vec<Entry>,
}

#[data]
pub struct Given {
    pub id: String,
    pub role: Option<Role>,
    #[serde(default)]
    pub team: bool,
}

fn key_of(grantee: &Grantee) -> Option<String> {
    match grantee {
        Grantee::User(id) => Some(format!("person-{id}")),
        Grantee::Group(id) => Some(format!("group-{id}")),
        _ => None,
    }
}

pub fn grantee_of(key: &str) -> Result<Grantee> {
    let person = key
        .strip_prefix("person-")
        .map(|id| Grantee::User(id.to_owned()));
    let group = key
        .strip_prefix("group-")
        .map(|id| Grantee::Group(id.to_owned()));
    person.or(group).ok_or_else(Error::not_found)
}

fn may_share(id: Id) -> Result<Form> {
    let held = rights::held(id)?;
    if held.mine.share {
        Ok(held.form)
    } else {
        Err(Error::denied())
    }
}

fn role_of(grantee: &Grantee, form: &[Share], results: &[Share]) -> Role {
    let has = |shares: &[Share], action: &str| {
        let mut given = shares.iter().filter(|share| share.grantee == *grantee);
        given.any(|share| share.actions.iter().any(|one| one == action))
    };
    match (has(form, "edit"), has(results, "view")) {
        (true, true) => Role::Both,
        (true, false) => Role::Edit,
        (false, true) => Role::Answers,
        (false, false) => Role::View,
    }
}

pub fn entries(shares: &[Share], role: impl Fn(&Grantee) -> Role) -> Result<Vec<Entry>> {
    let mut wanted: Vec<Grantee> = Vec::new();
    for share in shares {
        if key_of(&share.grantee).is_some() && !wanted.contains(&share.grantee) {
            wanted.push(share.grantee.clone());
        }
    }
    let parties = directory::lookup(&wanted)?;
    let entry = |grantee: &Grantee| {
        let found = parties.iter().find(|party| party.grantee() == *grantee);
        Some(Entry {
            who: Who {
                id: key_of(grantee)?,
                name: found.map_or_else(String::new, |party| party.name.clone()),
                group: matches!(grantee, Grantee::Group(_)),
            },
            role: role(grantee),
        })
    };
    Ok(wanted.iter().filter_map(entry).collect())
}

pub fn list(id: Id) -> Result<Shared> {
    let form = may_share(id)?;
    let on_form = Form::item(id).shares()?;
    let on_results = Results::item(id).shares()?;
    Ok(Shared {
        wide: form.wide,
        fill: entries(&Sheet::item(id).shares()?, |_| Role::Fill)?,
        team: entries(&on_form, |who| role_of(who, &on_form, &on_results))?,
    })
}

pub fn find(id: Id, text: &str) -> Result<Vec<Who>> {
    may_share(id)?;
    suggested(text)
}

pub fn suggested(text: &str) -> Result<Vec<Who>> {
    let text: String = text.trim().chars().take(MOST_NAME).collect();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let found = directory::find(&text, SUGGESTED)?;
    let who = |party: directory::Party| {
        Some(Who {
            id: key_of(&party.grantee())?,
            group: matches!(party.kind, PartyKind::Group),
            name: party.name,
        })
    };
    Ok(found.into_iter().filter_map(who).collect())
}

pub fn take_away(thing: &Resource, grantee: &Grantee) -> Result<()> {
    for share in thing.shares()? {
        if share.grantee == *grantee {
            sharing::revoke(share.id)?;
        }
    }
    Ok(())
}

pub fn give(id: Id, given: &Given) -> Result<Shared> {
    let form = may_share(id)?;
    let grantee = grantee_of(&given.id)?;
    if grantee == Grantee::User(form.owner) {
        return Err(refuse(
            "This form belongs to this person, who may do everything already.",
            "Das Formular gehört dieser Person, sie darf schon alles.",
        ));
    }
    if given.role.is_some() && directory::lookup(std::slice::from_ref(&grantee))?.is_empty() {
        return Err(Error::not_found());
    }
    let (sheet, paper, results) = (Sheet::item(id), Form::item(id), Results::item(id));
    if given.team {
        take_away(&paper, &grantee)?;
        take_away(&results, &grantee)?;
    } else {
        take_away(&sheet, &grantee)?;
    }
    match (given.team, given.role) {
        (_, None) => {}
        (false, Some(_)) => {
            sheet.share(&grantee, &["fill"])?;
        }
        (true, Some(role)) => {
            let edits = matches!(role, Role::Edit | Role::Both);
            let actions: &[&str] = if edits { &["view", "edit"] } else { &["view"] };
            paper.share(&grantee, actions)?;
            if matches!(role, Role::Answers | Role::Both) {
                results.share(&grantee, &["view"])?;
            }
        }
    }
    list(id)
}

pub fn set_wide(id: Id, wide: bool) -> Result<Shared> {
    may_share(id)?;
    let form = locked(id)?;
    let sheet = Sheet::item(id);
    take_away(&sheet, &Grantee::Everyone)?;
    if wide {
        sheet.share(&Grantee::Everyone, &["fill"])?;
    }
    acloud::live::changed(&Form { wide, ..form }.update()?)?;
    list(id)
}
