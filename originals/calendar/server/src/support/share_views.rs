use acloud_api as api;
use acloud_core::calendar::{BusyStatus, PersonBusy};
use acloud_core::collections::{Grantee, Role, ShareEntry};

pub fn role_in(role: api::ShareRole) -> Role {
    match role {
        api::ShareRole::Busy => Role::Busy,
        api::ShareRole::View => Role::View,
        api::ShareRole::Edit => Role::Edit,
        api::ShareRole::Manage => Role::Manage,
    }
}

const fn role_out(role: Role) -> api::ShareRole {
    match role {
        Role::Busy => api::ShareRole::Busy,
        Role::View => api::ShareRole::View,
        Role::Edit => api::ShareRole::Edit,
        Role::Manage | Role::Owner => api::ShareRole::Manage,
    }
}

pub fn share(entry: &ShareEntry) -> api::CollectionShare {
    let grantee = match &entry.grantee {
        Grantee::User {
            id,
            username,
            display_name,
        } => api::CollectionGrantee::User {
            person: api::Person {
                id: *id,
                username: username.clone(),
                display_name: display_name.clone(),
            },
        },
        Grantee::Group { id, name } => api::CollectionGrantee::Group {
            id: *id,
            name: name.clone(),
        },
    };
    api::CollectionShare {
        id: entry.id,
        grantee,
        role: role_out(entry.role),
    }
}

pub fn busy(found: &[PersonBusy]) -> Vec<api::PersonBusy> {
    found
        .iter()
        .map(|person| api::PersonBusy {
            user_id: person.user_id,
            name: person.name.clone(),
            is_visible: person.is_visible,
            intervals: person
                .intervals
                .iter()
                .map(|interval| api::BusyInterval {
                    start_ms: interval.start_ms,
                    end_ms: interval.end_ms,
                    status: match interval.status {
                        BusyStatus::Busy => api::BusyStatus::Busy,
                        BusyStatus::Tentative => api::BusyStatus::Tentative,
                    },
                })
                .collect(),
        })
        .collect()
}
