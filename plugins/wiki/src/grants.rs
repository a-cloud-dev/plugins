use acloud::prelude::*;
use acloud::sharing;

use crate::access::{Access, Role};
use crate::language::refuse;
use crate::restrictions::{EVERYONE, Party, named};
use crate::tables::Space;

#[data]
pub struct GrantRow {
    pub kind: String,
    pub id: String,
    pub name: String,
    pub role: Role,
}

#[data]
pub struct GrantInput {
    pub party: Party,
    #[serde(default)]
    pub role: Option<Role>,
}

pub fn list(access: &Access, space: Id) -> Result<Vec<GrantRow>> {
    access.require_space(space, Role::Admin)?;
    let shares = Space::item(space).shares()?;
    let held: Vec<(Party, Role)> = shares
        .iter()
        .filter_map(|share| Some((Party::of(&share.grantee), Role::of(&share.actions)?)))
        .filter(|(party, _)| !party.is_everyone())
        .collect();
    let parties: Vec<Party> = held.iter().map(|(party, _)| party.clone()).collect();
    let mut rows: Vec<GrantRow> = named(&parties)?
        .into_iter()
        .zip(held)
        .map(|(party, (_, role))| GrantRow {
            kind: party.kind,
            id: party.id,
            name: party.name,
            role,
        })
        .collect();
    rows.sort_by_key(|row| (std::cmp::Reverse(row.role), row.name.to_lowercase()));
    Ok(rows)
}

fn set_everyone(space: Id, role: Option<Role>) -> Result<()> {
    let found = Space::get(space)?;
    if found.kind == "personal" {
        return Err(refuse(
            "A personal space belongs to one person",
            "Ein persönlicher Bereich gehört einer Person",
        ));
    }
    if role == Some(Role::Admin) {
        return Err(refuse(
            "Not everyone can be an admin",
            "Nicht alle können verwalten",
        ));
    }
    Space {
        default_role: role.map(Role::rank),
        ..found
    }
    .update()?;
    Ok(())
}

pub fn set(access: &Access, space: Id, input: &GrantInput) -> Result<()> {
    access.require_space(space, Role::Admin)?;
    if input.party.kind == EVERYONE {
        return set_everyone(space, input.role);
    }
    let item = Space::item(space);
    let shares = item.shares()?;
    let grantee = input.party.grantee()?;
    let is_admin = |share: &&sharing::Share| Role::of(&share.actions) == Some(Role::Admin);
    let other_admins = shares
        .iter()
        .filter(is_admin)
        .any(|share| share.grantee != grantee);
    if input.role != Some(Role::Admin) && !other_admins {
        return Err(refuse(
            "A space needs at least one admin",
            "Ein Bereich braucht mindestens eine Person, die ihn verwaltet",
        ));
    }
    match input.role {
        Some(role) => {
            item.share(&grantee, role.actions())?;
        }
        None => {
            if let Some(share) = shares.iter().find(|share| share.grantee == grantee) {
                sharing::revoke(share.id)?;
            }
        }
    }
    Ok(())
}
