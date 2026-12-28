use std::collections::BTreeSet;

use acloud::ErrorKind;
use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::language::refuse;
use crate::tables::{
    NewRestriction, NewRestrictionMember, Restriction, RestrictionMember, WikiPage,
};
use crate::{guards, index};

const MOST_MEMBERS: usize = 100;
const MEMBER: &[&str] = &["view"];
const KEEPER: &[&str] = &["view", "edit", "delete", "share"];

#[data]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Party {
    pub kind: String,
    pub id: String,
}

#[data]
pub struct NamedParty {
    pub kind: String,
    pub id: String,
    pub name: String,
}

#[data]
pub struct RestrictionInput {
    #[serde(default)]
    pub view: Vec<Party>,
    #[serde(default)]
    pub edit: Vec<Party>,
}

#[data]
pub struct Restrictions {
    pub view: Vec<NamedParty>,
    pub edit: Vec<NamedParty>,
    pub inherited: Vec<InheritedFrom>,
}

#[data]
pub struct InheritedFrom {
    pub page: Id,
    pub title: Option<String>,
    pub kind: String,
}

pub const EVERYONE: &str = "everyone";

impl Party {
    pub fn new(kind: &str, id: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            id: id.to_owned(),
        }
    }

    fn is_everyone(&self) -> bool {
        self.kind == EVERYONE
    }

    pub fn grantee(&self) -> Result<Grantee> {
        match self.kind.as_str() {
            "user" => Ok(Grantee::User(self.id.clone())),
            "group" => Ok(Grantee::Group(self.id.clone())),
            EVERYONE => Ok(Grantee::Everyone),
            _ => Err(refuse(
                "Pick a person or a group",
                "Wähle eine Person oder Gruppe",
            )),
        }
    }

    pub fn of(grantee: &Grantee) -> Option<Self> {
        let (kind, id) = match grantee {
            Grantee::User(id) => ("user", id.as_str()),
            Grantee::Group(id) => ("group", id.as_str()),
            Grantee::Everyone => (EVERYONE, ""),
            _ => return None,
        };
        Some(Self {
            kind: kind.to_owned(),
            id: id.to_owned(),
        })
    }
}

pub fn named(parties: &[Party]) -> Result<Vec<NamedParty>> {
    let grantees = parties
        .iter()
        .map(Party::grantee)
        .collect::<Result<Vec<_>>>()?;
    let known: Vec<Grantee> = grantees
        .iter()
        .filter(|grantee| **grantee != Grantee::Everyone)
        .cloned()
        .collect();
    let mut names = Vec::new();
    for some in known.chunks(100) {
        names.extend(acloud::directory::lookup(some)?);
    }
    let shown = parties.iter().zip(&grantees).map(|(party, grantee)| {
        let found = names.iter().find(|name| &name.grantee() == grantee);
        let unknown = if party.is_everyone() { "" } else { "?" };
        NamedParty {
            kind: party.kind.clone(),
            id: party.id.clone(),
            name: found.map_or_else(|| unknown.to_owned(), |party| party.name.clone()),
        }
    });
    Ok(shown.collect())
}

fn members(page: Id, kind: &str) -> Result<Vec<NamedParty>> {
    let rows: Vec<(String, String)> = statement(
        "SELECT m.grantee_kind, m.grantee FROM restriction_member m JOIN restriction r ON r.id = m.restriction
         WHERE r.page = $1 AND r.kind = $2 ORDER BY m.id",
    )
    .bind(page)
    .bind(kind.to_owned())
    .rows()?;
    let parties: Vec<Party> = rows
        .into_iter()
        .map(|(kind, id)| Party { kind, id })
        .collect();
    named(&parties)
}

pub fn list(access: &Access, page: Id) -> Result<Restrictions> {
    access.page(page, Role::Edit)?;
    let inherited: Vec<(Id, String, String)> = statement(
        "SELECT p.id, p.title, r.kind FROM guard g JOIN restriction r ON r.id = g.restriction
         JOIN wiki_page p ON p.id = r.page WHERE g.page = $1 AND r.page <> $1 ORDER BY r.id",
    )
    .bind(page)
    .rows()?;
    let named = |id: Id, title: String| match access.page(id, Role::View) {
        Ok(_) => Some(title),
        Err(_) => None,
    };
    Ok(Restrictions {
        view: members(page, "view")?,
        edit: members(page, "edit")?,
        inherited: inherited
            .into_iter()
            .map(|(page, title, kind)| InheritedFrom {
                page,
                title: named(page, title),
                kind,
            })
            .collect(),
    })
}

fn write(page: Id, kind: &str, parties: &BTreeSet<Party>) -> Result<Id> {
    let made = Restriction::insert(NewRestriction {
        page,
        kind: kind.to_owned(),
    })?;
    RestrictionMember::insert_all(parties.iter().map(|party| NewRestrictionMember {
        restriction: made.id,
        grantee_kind: party.kind.clone(),
        grantee: party.id.clone(),
    }))?;
    Ok(made.id)
}

fn add(access: &Access, page: Id, kind: &str, parties: &BTreeSet<Party>) -> Result<()> {
    if parties.len() > MOST_MEMBERS {
        return Err(refuse(
            "Name at most 100 people and groups",
            "Nenne höchstens 100 Personen und Gruppen",
        ));
    }
    let made = write(page, kind, parties)?;
    let me = Grantee::User(access.me().to_owned());
    let mut shares = vec![(me.clone(), KEEPER)];
    for party in parties {
        let grantee = party.grantee()?;
        if grantee != me {
            shares.push((grantee, MEMBER));
        }
    }
    Restriction::item(made).register_shared(&shares)
}

pub fn holders(restriction: Id, people: &[String]) -> Result<Vec<String>> {
    match Restriction::item(restriction).who_may("view", people) {
        Err(error) if matches!(error.kind(), ErrorKind::Denied | ErrorKind::NotFound) => {
            let rows: Vec<(String,)> = statement(
                "SELECT grantee FROM restriction_member WHERE restriction = $1 AND grantee_kind = 'user'",
            )
            .bind(restriction)
            .rows()?;
            let named = rows.into_iter().map(|(person,)| person);
            Ok(named.filter(|person| people.contains(person)).collect())
        }
        answer => answer,
    }
}

fn limited_to(parties: &[Party]) -> BTreeSet<Party> {
    if parties.iter().any(Party::is_everyone) {
        return BTreeSet::new();
    }
    parties.iter().cloned().collect()
}

fn parties_of(restriction: Id) -> Result<Vec<Party>> {
    let rows: Vec<(String, String)> = statement(
        "SELECT grantee_kind, grantee FROM restriction_member WHERE restriction = $1 ORDER BY id",
    )
    .bind(restriction)
    .rows()?;
    let parties = rows.into_iter().map(|(kind, id)| Party { kind, id });
    Ok(parties.collect())
}

fn put_all(access: &Access, page: Id, held: &[(Id,)]) -> Result<()> {
    let view = match held {
        [] => return Ok(()),
        [(only,)] => parties_of(*only)?,
        _ => vec![Party {
            kind: "user".to_owned(),
            id: access.me().to_owned(),
        }],
    };
    let edit = Vec::new();
    set(access, page, &RestrictionInput { view, edit })
}

pub fn carry(access: &Access, from: Id, to: Id, is_top: bool) -> Result<()> {
    let held: Vec<(Id,)> = statement(
        "SELECT r.id FROM guard g JOIN restriction r ON r.id = g.restriction
         WHERE g.page = $1 AND g.kind = 'view' AND (r.page = $1 OR $3)
           AND r.id NOT IN (SELECT restriction FROM guard WHERE page = $2)",
    )
    .bind(from)
    .bind(to)
    .bind(is_top)
    .rows()?;
    put_all(access, to, &held)
}

pub fn view_guards(page: Id) -> Result<Vec<(Id,)>> {
    statement(
        "SELECT restriction FROM guard WHERE page = $1 AND kind = 'view' ORDER BY restriction",
    )
    .bind(page)
    .rows()
}

pub fn keep_after_move(access: &Access, page: Id, before: &[(Id,)]) -> Result<()> {
    if view_guards(page)?.is_empty() {
        put_all(access, page, before)?;
    }
    Ok(())
}

pub fn close(page: Id, person: &str, kinds: &[&str]) -> Result<()> {
    let only = Party {
        kind: "user".to_owned(),
        id: person.to_owned(),
    };
    statement("DELETE FROM restriction WHERE page = $1")
        .bind(page)
        .execute()?;
    for kind in kinds {
        write(page, kind, &BTreeSet::from([only.clone()]))?;
    }
    guards::rebuild(page)
}

pub fn set(access: &Access, page: Id, input: &RestrictionInput) -> Result<()> {
    access.editable(page)?;
    let old: Vec<(Id,)> = statement("SELECT id FROM restriction WHERE page = $1")
        .bind(page)
        .rows()?;
    statement("DELETE FROM restriction WHERE page = $1")
        .bind(page)
        .execute()?;
    let myself = Party {
        kind: "user".to_owned(),
        id: access.me().to_owned(),
    };
    let editors = limited_to(&input.edit);
    let viewers = limited_to(&input.view);
    if !editors.is_empty() {
        let mut all = editors.clone();
        all.insert(myself.clone());
        add(access, page, "edit", &all)?;
    }
    if !viewers.is_empty() {
        let mut all: BTreeSet<Party> = viewers.union(&editors).cloned().collect();
        all.insert(myself);
        add(access, page, "view", &all)?;
    }
    for (id,) in old {
        let item = Restriction::item(id);
        if item.can("delete")? && item.can("share")? {
            item.unregister()?;
        }
    }
    guards::rebuild(page)?;
    let below = guards::subtree(page)?;
    crate::rooms::align(&below)?;
    index::refresh(&below)?;
    crate::live::text_changed(page)?;
    crate::live::tree_changed(WikiPage::get(page)?.space)
}
