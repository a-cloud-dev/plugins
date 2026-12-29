use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::directory::{self, PartyKind};
use acloud::prelude::*;

use crate::access::{Held, Role};
use crate::language::{pick, refuse};
use crate::tables::Project;

const MOST_FOUND: u32 = 10;
const AT_ONCE: usize = 100;

#[data]
pub struct Named {
    pub id: String,
    pub title: String,
    pub group: bool,
    pub role: Option<Role>,
}

#[data]
pub struct Sharing {
    pub owner: Named,
    pub entries: Vec<Named>,
}

pub struct Names(BTreeMap<String, String>);

impl Names {
    pub fn of<'a>(people: impl IntoIterator<Item = &'a String>) -> Result<Self> {
        let mut wanted: Vec<&String> = people.into_iter().collect();
        wanted.sort();
        wanted.dedup();
        let mut names = BTreeMap::new();
        for some in wanted.chunks(AT_ONCE) {
            let grantees: Vec<Grantee> =
                some.iter().map(|id| Grantee::User((*id).clone())).collect();
            let found = directory::lookup(&grantees)?;
            names.extend(found.into_iter().map(|party| (party.id, party.name)));
        }
        Ok(Self(names))
    }

    pub fn name(&self, person: &str) -> String {
        let gone = || pick("Somebody who left", "Jemand, der nicht mehr da ist").to_owned();
        self.0.get(person).cloned().unwrap_or_else(gone)
    }
}

pub fn wrote(project: Id) -> Result<()> {
    wrote_by(project, vec![me()?.id])
}

pub fn wrote_by(project: Id, people: Vec<String>) -> Result<()> {
    let me = me()?.id;
    let writers: Option<(Json<Vec<String>>,)> =
        statement("SELECT writers FROM project WHERE id = $1 FOR UPDATE")
            .bind(project)
            .one()?;
    let mut writers = writers.map(|(held,)| held.0).unwrap_or_default();
    for person in people {
        if !writers.contains(&person) {
            writers.push(person);
        }
    }
    statement("UPDATE project SET writers = $2, changed_at = $3, changed_by = $4 WHERE id = $1")
        .bind(project)
        .bind(Json(writers))
        .bind(Timestamp::now())
        .bind(me)
        .execute()?;
    crate::index::soon(project)?;
    acloud::live::changed(Subject::new("project", project))
}

fn key(grantee: &Grantee) -> Option<String> {
    match grantee {
        Grantee::User(id) => Some(format!("user:{id}")),
        Grantee::Group(id) => Some(format!("group:{id}")),
        Grantee::Everyone => Some("everyone".to_owned()),
        _ => None,
    }
}

fn grantee(key: &str) -> Result<Grantee> {
    match key.split_once(':') {
        Some(("user", id)) => Ok(Grantee::User(id.to_owned())),
        Some(("group", id)) => Ok(Grantee::Group(id.to_owned())),
        None if key == "everyone" => Ok(Grantee::Everyone),
        _ => Err(Error::not_found()),
    }
}

pub fn find(text: &str) -> Result<Vec<Named>> {
    let everyone = pick("Everybody here", "Alle hier");
    let words = text.trim().to_lowercase();
    let mut found = Vec::new();
    if !words.is_empty() && everyone.to_lowercase().starts_with(&words) {
        found.push(Named {
            id: "everyone".to_owned(),
            title: everyone.to_owned(),
            group: true,
            role: None,
        });
    }
    for party in directory::find(text, MOST_FOUND)? {
        let is_group = party.kind == PartyKind::Group;
        let kind = if is_group { "group" } else { "user" };
        found.push(Named {
            id: format!("{kind}:{}", party.id),
            title: party.name,
            group: is_group,
            role: None,
        });
    }
    Ok(found)
}

pub fn sharing(held: &Held) -> Result<Sharing> {
    let (project, me) = (&held.project, &held.me);
    let shares = Project::item(project.id).shares()?;
    let grantees: Vec<Grantee> = shares.iter().map(|share| share.grantee.clone()).collect();
    let mut wanted = grantees.clone();
    wanted.push(Grantee::User(me.clone()));
    wanted.retain(|one| *one != Grantee::Everyone);
    let names: BTreeMap<String, String> = directory::lookup(&wanted)?
        .into_iter()
        .filter_map(|party| Some((key(&party.grantee())?, party.name)))
        .collect();
    let named = |id: String, role: Option<Role>| Named {
        title: match id.as_str() {
            "everyone" => pick("Everybody here", "Alle hier").to_owned(),
            id => names.get(id).cloned().unwrap_or_else(|| "?".to_owned()),
        },
        group: !id.starts_with("user:"),
        id,
        role,
    };
    let owner = format!("user:{me}");
    let entries = shares
        .iter()
        .filter_map(|share| Some(named(key(&share.grantee)?, Role::of(&share.actions))))
        .filter(|one| one.id != owner)
        .collect();
    Ok(Sharing {
        owner: named(owner, Some(Role::Owner)),
        entries,
    })
}

pub fn let_in(held: &Held, id: &str, role: Option<Role>) -> Result<()> {
    let project = &held.project;
    let to = grantee(id)?;
    if to == Grantee::User(held.me.clone()) {
        return Err(refuse(
            "The owner always has access",
            "Die Person, der das Projekt gehört, hat immer Zugriff",
        ));
    }
    let item = Project::item(project.id);
    match role {
        Some(role) => {
            item.share(&to, role.min(Role::Edit).actions())?;
        }
        None => {
            for share in item.shares()? {
                if share.grantee == to {
                    acloud::sharing::revoke(share.id)?;
                }
            }
        }
    }
    acloud::live::changed(Subject::new("project", project.id))
}
