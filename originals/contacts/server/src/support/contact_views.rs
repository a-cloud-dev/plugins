use acloud_api as api;
use acloud_core::collections::{Collection, Role};
use acloud_core::contacts::{BookEntry, Changed, Listing};

use crate::http::Result;
use crate::support::calendar_views::convert;

fn rights(role: Role) -> api::AddressBookRights {
    api::AddressBookRights {
        may_read: role.sees_details(),
        may_write: role.can_write(),
        may_admin: role.can_manage(),
        may_delete: role == Role::Owner,
    }
}

pub fn book(entry: &BookEntry) -> api::AddressBookView {
    let name = if entry.collection.display_name.is_empty() {
        entry.collection.uri.clone()
    } else {
        entry.collection.display_name.clone()
    };
    let owner = entry
        .owner_display_name
        .as_deref()
        .or(entry.owner_name.as_deref());
    api::AddressBookView {
        id: entry.home_uri.clone(),
        name: owner.map_or_else(|| name.clone(), |owner| format!("{name} ({owner})")),
        is_default: entry.collection.is_default && owner.is_none(),
        owner: owner.map(str::to_owned),
        rights: rights(entry.role),
    }
}

pub fn owned(collection: &Collection) -> api::AddressBookView {
    api::AddressBookView {
        id: collection.uri.clone(),
        name: if collection.display_name.is_empty() {
            collection.uri.clone()
        } else {
            collection.display_name.clone()
        },
        is_default: collection.is_default,
        owner: None,
        rights: rights(Role::Owner),
    }
}

pub fn list(found: &Listing) -> Result<api::ContactList> {
    Ok(api::ContactList {
        contacts: convert(&found.contacts)?,
        labels: convert(&found.labels)?,
        total: found.total,
        is_truncated: found.is_truncated,
    })
}

pub fn changes(found: &Changed) -> Result<api::ContactChanges> {
    let changes = found
        .changes
        .iter()
        .map(|change| {
            Ok(api::ContactChange {
                id: change.id.clone(),
                after: change.after.as_ref().map(convert).transpose()?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(api::ContactChanges {
        change_id: found.change_id.clone(),
        changes,
    })
}
