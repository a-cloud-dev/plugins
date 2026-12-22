use serde::{Deserialize, Serialize};
use ts_rs::{Config, ExportError, TS};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatRoomView {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub encrypted: bool,
    pub invited: bool,
    #[ts(type = "number")]
    pub unread: i64,
    #[ts(type = "number")]
    pub highlights: i64,
    pub preview: String,
    #[ts(type = "number")]
    pub latest_at: i64,
    pub peer: Option<String>,
    pub avatar: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatMember {
    pub user_id: String,
    pub role: String,
    pub username: String,
    pub name: String,
    pub membership: String,
    #[ts(type = "number")]
    pub power: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatReaction {
    pub key: String,
    #[ts(type = "number")]
    pub count: i64,
    pub mine: bool,
    pub names: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatMedia {
    pub id: String,
    pub name: String,
    pub mime: String,
    #[ts(type = "number")]
    pub size: i64,
    pub image: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatQuote {
    pub id: String,
    pub sender_name: String,
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatMessage {
    pub id: String,
    pub sender: String,
    pub sender_name: String,
    pub sender_username: String,
    #[ts(type = "number")]
    pub at: i64,
    pub kind: String,
    pub body: String,
    pub own: bool,
    pub edited: bool,
    pub redacted: bool,
    pub mentions_me: bool,
    pub encrypted: bool,
    pub reply_to: Option<ChatQuote>,
    pub thread_root: Option<String>,
    #[ts(type = "number")]
    pub thread_replies: i64,
    pub reactions: Vec<ChatReaction>,
    pub media: Option<ChatMedia>,
    pub file: Option<ChatFileRef>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatThread {
    pub root: ChatMessage,
    pub replies: Vec<ChatMessage>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatCallState {
    pub available: bool,
    pub active: bool,
    pub code: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatRoomDetail {
    pub id: String,
    pub name: String,
    pub topic: String,
    pub kind: String,
    pub encrypted: bool,
    pub can_send: bool,
    pub can_invite: bool,
    pub avatar: Option<String>,
    pub notifications: String,
    pub can_manage: bool,
    pub members: Vec<ChatMember>,
    pub messages: Vec<ChatMessage>,
    pub has_more: bool,
    #[ts(type = "number")]
    pub window: i64,
    pub thread: Option<ChatThread>,
    pub hits: Vec<ChatSearchHit>,
    pub typing: Vec<String>,
    pub seen_by: Vec<String>,
    pub first_unread: Option<String>,
    pub call: ChatCallState,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatNotificationView {
    pub room_id: String,
    pub room_name: String,
    pub event_id: String,
    pub sender_name: String,
    pub body: String,
    pub highlight: bool,
    pub read: bool,
    #[ts(type = "number")]
    pub at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatPerson {
    pub username: String,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatHome {
    pub rooms: Vec<ChatRoomView>,
    pub room: Option<ChatRoomDetail>,
    pub notifications: Vec<ChatNotificationView>,
    pub people: Vec<ChatPerson>,
    pub calls: bool,
    pub push_enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct SendChatMessage {
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub reply_to: Option<String>,
    #[serde(default)]
    pub thread_root: Option<String>,
    #[serde(default)]
    pub mentions: Vec<String>,
    #[serde(default)]
    pub media_id: Option<String>,
    #[serde(default)]
    pub txn: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct EditChatMessage {
    pub body: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ReactChatMessage {
    pub key: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ReadChatRoom {
    pub event_id: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct TypingChatRoom {
    pub typing: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CreateChatRoom {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub members: Vec<String>,
    #[serde(default)]
    pub direct: bool,
    #[serde(default)]
    pub encrypted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct InviteChatMember {
    pub username: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatUpload {
    pub media_id: String,
    pub media: ChatMedia,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatCallJoin {
    pub url: String,
    pub token: String,
    pub identity: String,
    pub room: String,
}

pub fn export_chat_types(config: &Config) -> Result<(), ExportError> {
    ChatFileRef::export_all(config)?;
    ShareFileToChat::export_all(config)?;
    SaveChatFile::export_all(config)?;
    ChatSearchHit::export_all(config)?;
    UpdateChatRoom::export_all(config)?;
    SetChatRole::export_all(config)?;
    SetChatNotifications::export_all(config)?;
    ChatRoomView::export_all(config)?;
    ChatMember::export_all(config)?;
    ChatReaction::export_all(config)?;
    ChatMedia::export_all(config)?;
    ChatQuote::export_all(config)?;
    ChatMessage::export_all(config)?;
    ChatThread::export_all(config)?;
    ChatCallState::export_all(config)?;
    ChatRoomDetail::export_all(config)?;
    ChatNotificationView::export_all(config)?;
    ChatPerson::export_all(config)?;
    ChatHome::export_all(config)?;
    SendChatMessage::export_all(config)?;
    EditChatMessage::export_all(config)?;
    ReactChatMessage::export_all(config)?;
    ReadChatRoom::export_all(config)?;
    TypingChatRoom::export_all(config)?;
    CreateChatRoom::export_all(config)?;
    InviteChatMember::export_all(config)?;
    ChatUpload::export_all(config)?;
    ChatCallJoin::export_all(config)?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct UpdateChatRoom {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub topic: Option<String>,
    #[serde(default)]
    pub avatar_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct SetChatRole {
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct SetChatNotifications {
    pub mode: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatSearchHit {
    pub id: String,
    pub sender_name: String,
    pub body: String,
    #[ts(type = "number")]
    pub at: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ChatFileRef {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub role: String,
    #[serde(default)]
    pub access: crate::ResourceAccess,
    #[serde(default)]
    pub masked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct ShareFileToChat {
    #[ts(type = "number")]
    pub file_id: i64,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct SaveChatFile {
    #[ts(type = "number")]
    pub folder_id: i64,
}
