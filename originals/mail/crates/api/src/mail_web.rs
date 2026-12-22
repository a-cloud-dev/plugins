use serde::{Deserialize, Serialize};
use ts_rs::{Config, ExportError, TS};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailboxView {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub role: Option<String>,
    #[ts(type = "number")]
    pub total: i64,
    #[ts(type = "number")]
    pub unseen: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailPerson {
    pub name: String,
    pub address: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailRef {
    #[ts(type = "number")]
    pub mailbox_id: i64,
    #[ts(type = "number")]
    pub uid: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailRowView {
    pub message: MailRef,
    #[ts(type = "number")]
    pub thread_id: i64,
    pub subject: String,
    pub from: String,
    pub preview: String,
    #[ts(type = "number")]
    pub sent_at: i64,
    #[ts(type = "number")]
    pub count: i64,
    #[ts(type = "number")]
    pub unseen: i64,
    pub flagged: bool,
    pub has_attachment: bool,
    pub draft: bool,
    pub labels: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailListView {
    #[ts(type = "number | null")]
    pub folder: Option<i64>,
    pub query: String,
    pub label: Option<String>,
    pub rows: Vec<MailRowView>,
    #[ts(type = "number")]
    pub offset: i64,
    pub has_more: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailAttachmentView {
    #[ts(type = "number")]
    pub index: i64,
    pub name: String,
    pub content_type: String,
    #[ts(type = "number")]
    pub size: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailMessageView {
    pub message: MailRef,
    pub subject: String,
    pub from: MailPerson,
    pub to: Vec<MailPerson>,
    pub cc: Vec<MailPerson>,
    pub bcc: Vec<MailPerson>,
    #[ts(type = "number")]
    pub sent_at: i64,
    pub seen: bool,
    pub flagged: bool,
    pub answered: bool,
    pub draft: bool,
    pub labels: Vec<String>,
    pub text: String,
    pub body: Option<crate::MailBody>,
    pub attachments: Vec<MailAttachmentView>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailThreadView {
    #[ts(type = "number")]
    pub thread_id: i64,
    pub subject: String,
    pub messages: Vec<MailMessageView>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "lowercase")]
pub enum MailFlag {
    Seen,
    Flagged,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailFlagRequest {
    #[ts(type = "number")]
    pub mailbox_id: i64,
    #[ts(type = "number[]")]
    pub uids: Vec<i64>,
    #[ts(type = "number | null")]
    pub thread_id: Option<i64>,
    pub flag: MailFlag,
    pub value: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "lowercase")]
pub enum MailDestination {
    Inbox,
    Archive,
    Junk,
    Trash,
    Delete,
    Folder,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailMoveRequest {
    #[ts(type = "number")]
    pub mailbox_id: i64,
    #[ts(type = "number[]")]
    pub uids: Vec<i64>,
    #[ts(type = "number | null")]
    pub thread_id: Option<i64>,
    pub to: MailDestination,
    #[ts(type = "number | null")]
    pub target_id: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailFolderRequest {
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailSenderView {
    pub name: String,
    pub address: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailComposeFields {
    pub from: String,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    pub subject: String,
    pub body: String,
    pub reply_to: Option<MailRef>,
    pub source: Option<MailRef>,
    #[ts(type = "number[]")]
    pub keep: Vec<i64>,
    #[ts(type = "number[]")]
    pub file_ids: Vec<i64>,
    pub draft: Option<MailRef>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailDraftSaved {
    pub draft: MailRef,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailSettingsView {
    pub signature: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailSuggestion {
    pub name: String,
    pub address: String,
    pub source: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailSavedFile {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub folder_id: i64,
    pub name: String,
    pub folder_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailRuleView {
    #[ts(type = "number")]
    pub id: i64,
    pub field: String,
    pub contains: String,
    pub action: String,
    #[ts(type = "number | null")]
    pub target_id: Option<i64>,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailRuleRequest {
    pub field: String,
    pub contains: String,
    pub action: String,
    #[ts(type = "number | null")]
    pub target_id: Option<i64>,
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailVacationView {
    pub enabled: bool,
    pub subject: String,
    pub body: String,
    #[ts(type = "number | null")]
    pub starts_at: Option<i64>,
    #[ts(type = "number | null")]
    pub ends_at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct MailLabelRequest {
    #[ts(type = "number")]
    pub mailbox_id: i64,
    #[ts(type = "number[]")]
    pub uids: Vec<i64>,
    #[ts(type = "number | null")]
    pub thread_id: Option<i64>,
    pub label: String,
    pub value: bool,
}

pub fn export_mail_web_types(config: &Config) -> Result<(), ExportError> {
    MailboxView::export_all(config)?;
    MailPerson::export_all(config)?;
    MailRef::export_all(config)?;
    MailRowView::export_all(config)?;
    MailListView::export_all(config)?;
    MailAttachmentView::export_all(config)?;
    MailMessageView::export_all(config)?;
    MailThreadView::export_all(config)?;
    MailFlag::export_all(config)?;
    MailFlagRequest::export_all(config)?;
    MailDestination::export_all(config)?;
    MailMoveRequest::export_all(config)?;
    MailFolderRequest::export_all(config)?;
    MailSenderView::export_all(config)?;
    MailComposeFields::export_all(config)?;
    MailDraftSaved::export_all(config)?;
    MailSettingsView::export_all(config)?;
    MailSuggestion::export_all(config)?;
    MailSavedFile::export_all(config)?;
    MailLabelRequest::export_all(config)?;
    MailRuleView::export_all(config)?;
    MailRuleRequest::export_all(config)?;
    MailVacationView::export_all(config)?;
    crate::export_mail_block_types(config)?;
    Ok(())
}
