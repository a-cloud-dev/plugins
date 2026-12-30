use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::directory::{self, PartyKind};
use acloud::prelude::*;

use crate::access::{Held, Role, belongs_to};
use crate::language::{pick, refuse};
use crate::notify;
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
    let me = me()?.id;
    name_writer(project, &me)?;
    changed(project, Some(&me))
}

pub fn name_writer(project: Id, person: &str) -> Result<()> {
    statement(
        "UPDATE project SET writers = writers || to_jsonb($2::text)
         WHERE id = $1 AND NOT writers @> to_jsonb($2::text)",
    )
    .bind(project)
    .bind(person.to_owned())
    .execute()?;
    Ok(())
}

pub fn changed(project: Id, by: Option<&str>) -> Result<()> {
    statement(
        "UPDATE project SET changed_at = $2, changed_by = coalesce($3, changed_by) WHERE id = $1",
    )
    .bind(project)
    .bind(Timestamp::now())
    .bind(by.map(str::to_owned))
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

pub fn give(held: &Held, id: &str) -> Result<()> {
    let project = &held.project;
    let item = Project::item(project.id);
    let to = match grantee(id)? {
        Grantee::User(to) if to != held.me => to,
        _ => return Err(Error::not_found()),
    };
    if !item.people("edit")?.contains(&to) {
        return Err(refuse(
            "Let this person write in the project first",
            "Lass diese Person zuerst im Projekt schreiben",
        ));
    }
    item.share(&Grantee::User(held.me.clone()), Role::Edit.actions())?;
    item.transfer(&to)?;
    belongs_to(project.id, &to)?;
    if let Err(why) = acloud::db::attempt(|| notify::given(held, &to)) {
        acloud::log::warn!("the new owner was not told: {}", why.message());
    }
    Ok(())
}
