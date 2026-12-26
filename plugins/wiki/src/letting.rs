use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::grants::{self, GrantInput};
use crate::restrictions::{self, NamedParty, Party, RestrictionInput};
use crate::tables::WikiPage;

pub struct Missing {
    pub space: bool,
    pub pages: BTreeMap<Id, String>,
}

fn is_named(guard: Id, person: &str) -> Result<bool> {
    let found: Option<(bool,)> = statement(
        "SELECT EXISTS (SELECT 1 FROM restriction_member WHERE restriction = $1
             AND (grantee_kind = 'everyone' OR grantee_kind = 'user' AND grantee = $2))",
    )
    .bind(guard)
    .bind(person.to_owned())
    .one()?;
    Ok(found == Some((true,)))
}

pub fn missing(access: &Access, page: &WikiPage, person: &str) -> Result<Missing> {
    let guards: Vec<(Id, Id, String)> = statement(
        "SELECT r.id, p.id, p.title FROM guard g JOIN restriction r ON r.id = g.restriction
         JOIN wiki_page p ON p.id = r.page WHERE g.page = $1 AND g.kind = 'view' ORDER BY r.id",
    )
    .bind(page.id)
    .rows()?;
    let guard = guards.iter().map(|(guard, _, _)| *guard);
    let keys: Vec<Id> = guard.filter(|guard| access.holds(*guard)).collect();
    let theirs = Access::in_space((person, ""), page.space, &keys)?;
    let role = theirs.role_in(page.space);
    if role == Some(Role::Admin) || page.owner == person && role.is_some() {
        return Ok(Missing {
            space: false,
            pages: BTreeMap::new(),
        });
    }
    let mut pages = BTreeMap::new();
    for (guard, page, title) in guards {
        if !theirs.holds(guard) && !is_named(guard, person)? {
            pages.insert(page, title);
        }
    }
    Ok(Missing {
        space: role.is_none(),
        pages,
    })
}

impl Missing {
    pub fn is_nothing(&self) -> bool {
        !self.space && self.pages.is_empty()
    }

    pub fn may_be_given(&self, access: &Access, page: &WikiPage) -> bool {
        let opens_space = !self.space || access.role_in(page.space) == Some(Role::Admin);
        opens_space && self.pages.keys().all(|id| access.editable(*id).is_ok())
    }

    pub fn let_in(
        &self,
        access: &Access,
        page: &WikiPage,
        (person, role): (&str, Role),
    ) -> Result<()> {
        let party = Party {
            kind: "user".to_owned(),
            id: person.to_owned(),
        };
        for page in self.pages.keys() {
            open_to(access, *page, &party)?;
        }
        if self.space {
            let role = Some(role);
            grants::set(access, page.space, &GrantInput { party, role })?;
        }
        Ok(())
    }
}

fn parties(held: Vec<NamedParty>) -> Vec<Party> {
    let plain = held.into_iter().map(|one| Party {
        kind: one.kind,
        id: one.id,
    });
    plain.collect()
}

fn open_to(access: &Access, page: Id, party: &Party) -> Result<()> {
    let held = restrictions::list(access, page)?;
    let mut view = parties(held.view);
    view.push(party.clone());
    let edit = parties(held.edit);
    restrictions::set(access, page, &RestrictionInput { view, edit })
}
