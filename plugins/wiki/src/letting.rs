use std::collections::BTreeMap;

use acloud::db::statement;
use acloud::prelude::*;

use crate::access::{Access, Role};
use crate::grants::{self, GrantInput};
use crate::restrictions::{self, NamedParty, Party, RestrictionInput};
use crate::tables::{Space, WikiPage};

pub struct Missing {
    pub space: bool,
    pub pages: BTreeMap<Id, String>,
}

fn is_named(guard: Id, kind: &str, id: &str) -> Result<bool> {
    let found: Option<(bool,)> = statement(
        "SELECT EXISTS (SELECT 1 FROM restriction_member WHERE restriction = $1
             AND (grantee_kind = 'everyone' OR grantee_kind = $3 AND grantee = $2))",
    )
    .bind(guard)
    .bind(id.to_owned())
    .bind(kind.to_owned())
    .one()?;
    Ok(found == Some((true,)))
}

fn guards_of(page: Id) -> Result<Vec<(Id, Id, String)>> {
    statement(
        "SELECT r.id, p.id, p.title FROM guard g JOIN restriction r ON r.id = g.restriction
         JOIN wiki_page p ON p.id = r.page WHERE g.page = $1 AND g.kind = 'view' ORDER BY r.id",
    )
    .bind(page)
    .rows()
}

fn role_of(access: &Access, space: Id, group: &str) -> Result<Option<Role>> {
    if access.role_in(space) != Some(Role::Admin) {
        return Ok(Some(Role::View));
    }
    let shares = Space::item(space).shares()?.into_iter();
    let theirs = shares.filter(|share| match &share.grantee {
        Grantee::Group(id) => id == group,
        grantee => *grantee == Grantee::Everyone,
    });
    Ok(theirs.filter_map(|share| Role::of(&share.actions)).max())
}

pub fn missing_as_group(access: &Access, page: &WikiPage, group: &str) -> Result<Missing> {
    let role = role_of(access, page.space, group)?;
    let mut pages = BTreeMap::new();
    if role != Some(Role::Admin) {
        for (guard, page, title) in guards_of(page.id)? {
            if !is_named(guard, "group", group)? {
                pages.insert(page, title);
            }
        }
    }
    let space = role.is_none();
    Ok(Missing { space, pages })
}

pub fn missing(access: &Access, page: &WikiPage, person: &str) -> Result<Missing> {
    let guards = guards_of(page.id)?;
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
        if !theirs.holds(guard) && !is_named(guard, "user", person)? {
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
        (party, role): (&Party, Role),
    ) -> Result<()> {
        for page in self.pages.keys() {
            open_to(access, *page, party)?;
        }
        if self.space {
            let input = GrantInput {
                party: party.clone(),
                role: Some(role),
            };
            grants::set(access, page.space, &input)?;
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
