use serde::{Deserialize, Serialize};
use ts_rs::{Config, ExportError, TS};

use crate::contacts::{
    Address, ContactFields, ContactPatch, ContactSummary, ContactView, DuplicateGroup, LabelCount,
    LabeledValue,
};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct AddressBookView {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub owner: Option<String>,
    pub rights: AddressBookRights,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct AddressBookRights {
    pub may_read: bool,
    pub may_write: bool,
    pub may_admin: bool,
    pub may_delete: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct AddressBookName {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ContactList {
    pub contacts: Vec<ContactSummary>,
    pub labels: Vec<LabelCount>,
    #[ts(type = "number")]
    pub total: i64,
    pub is_truncated: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ContactCounts {
    #[ts(type = "number")]
    pub total: i64,
    pub labels: Vec<LabelCount>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct BookDuplicates {
    pub book: String,
    pub group: DuplicateGroup,
    pub members: Vec<ContactView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts", optional_fields)]
#[serde(rename_all = "camelCase")]
pub struct CreateContactRequest {
    pub fields: ContactFields,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct UpdateContactRequest {
    pub patch: ContactPatch,
    pub expected_etag: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct RelabelRequest {
    pub uids: Vec<String>,
    pub add: Vec<String>,
    pub remove: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MergeRequest {
    pub keep: String,
    pub absorb: Vec<String>,
    pub fields: ContactFields,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ContactChange {
    pub id: String,
    pub after: Option<ContactView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ContactChanges {
    pub change_id: String,
    pub changes: Vec<ContactChange>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ImportResult {
    #[ts(type = "number")]
    pub created: i64,
    #[ts(type = "number")]
    pub skipped: i64,
    pub failed: Vec<String>,
    pub change_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct BirthdayView {
    pub id: String,
    pub uid: String,
    pub address_book_id: String,
    pub name: String,
    pub date: String,
    #[ts(type = "number | null")]
    pub age: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct BirthdayRange {
    pub birthdays: Vec<BirthdayView>,
}

pub fn export_contact_types(config: &Config) -> Result<(), ExportError> {
    LabeledValue::export_all(config)?;
    Address::export_all(config)?;
    ContactFields::export_all(config)?;
    ContactPatch::export_all(config)?;
    ContactView::export_all(config)?;
    ContactSummary::export_all(config)?;
    LabelCount::export_all(config)?;
    DuplicateGroup::export_all(config)?;
    AddressBookView::export_all(config)?;
    AddressBookRights::export_all(config)?;
    AddressBookName::export_all(config)?;
    ContactList::export_all(config)?;
    ContactCounts::export_all(config)?;
    BookDuplicates::export_all(config)?;
    CreateContactRequest::export_all(config)?;
    UpdateContactRequest::export_all(config)?;
    RelabelRequest::export_all(config)?;
    MergeRequest::export_all(config)?;
    ContactChange::export_all(config)?;
    ContactChanges::export_all(config)?;
    ImportResult::export_all(config)?;
    BirthdayView::export_all(config)?;
    BirthdayRange::export_all(config)?;
    Ok(())
}
