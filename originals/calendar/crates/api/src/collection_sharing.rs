use serde::{Deserialize, Serialize};
use ts_rs::{Config, ExportError, TS};

use crate::account::Person;
use crate::calendar::ParticipationStatus;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "lowercase")]
pub enum ShareRole {
    Busy,
    View,
    Edit,
    Manage,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
#[serde(tag = "kind")]
pub enum CollectionGrantee {
    User {
        person: Person,
    },
    Group {
        #[ts(type = "number")]
        id: i64,
        name: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CollectionShare {
    #[ts(type = "number")]
    pub id: i64,
    pub grantee: CollectionGrantee,
    pub role: ShareRole,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
#[serde(tag = "kind")]
pub enum NewCollectionGrantee {
    User {
        #[ts(type = "number")]
        id: i64,
    },
    Group {
        #[ts(type = "number")]
        id: i64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CreateCollectionShare {
    pub grantee: NewCollectionGrantee,
    pub role: ShareRole,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct UpdateCollectionShare {
    pub role: ShareRole,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct RsvpRequest {
    pub status: ParticipationStatus,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "lowercase")]
pub enum BusyStatus {
    Busy,
    Tentative,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct BusyInterval {
    #[ts(type = "number")]
    pub start_ms: i64,
    #[ts(type = "number")]
    pub end_ms: i64,
    pub status: BusyStatus,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct PersonBusy {
    #[ts(type = "number")]
    pub user_id: i64,
    pub name: String,
    pub is_visible: bool,
    pub intervals: Vec<BusyInterval>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct FreeBusyAnswer {
    #[ts(type = "number")]
    pub from_ms: i64,
    #[ts(type = "number")]
    pub to_ms: i64,
    pub people: Vec<PersonBusy>,
}

pub fn export_sharing_types(config: &Config) -> Result<(), ExportError> {
    ShareRole::export_all(config)?;
    CollectionGrantee::export_all(config)?;
    CollectionShare::export_all(config)?;
    NewCollectionGrantee::export_all(config)?;
    CreateCollectionShare::export_all(config)?;
    UpdateCollectionShare::export_all(config)?;
    RsvpRequest::export_all(config)?;
    BusyStatus::export_all(config)?;
    BusyInterval::export_all(config)?;
    PersonBusy::export_all(config)?;
    FreeBusyAnswer::export_all(config)?;
    Ok(())
}

pub fn export_dav_types(config: &Config) -> Result<(), ExportError> {
    crate::export_calendar_types(config)?;
    crate::export_contact_types(config)?;
    crate::export_search_types(config)?;
    crate::export_notification_types(config)?;
    crate::export_suite_types(config)?;
    crate::export_projects_types(config)?;
    export_sharing_types(config)
}
