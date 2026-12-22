use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use crate::OfficePermission;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct SubmitOp {
    pub client_op_id: String,
    #[ts(type = "number")]
    pub base_seq: i64,
    pub command: String,
    #[ts(type = "unknown")]
    pub params: Value,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct SubmitOps {
    pub connection: String,
    #[ts(type = "number")]
    pub epoch: i64,
    pub ops: Vec<SubmitOp>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct Ack {
    pub client_op_id: String,
    #[ts(type = "number")]
    pub seq: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct Submitted {
    #[ts(type = "number")]
    pub epoch: i64,
    #[ts(type = "number")]
    pub head: i64,
    pub acks: Vec<Ack>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct Focus {
    pub unit: String,
    #[ts(type = "unknown")]
    pub range: Value,
    pub typing: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct PresenceUpdate {
    pub connection: String,
    pub focus: Option<Focus>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CollabParticipant {
    #[ts(type = "number")]
    pub user_id: i64,
    pub connection: String,
    pub name: String,
    pub color: String,
    pub avatar: Option<String>,
    pub permission: OfficePermission,
    pub focus: Option<Focus>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "snake_case")]
pub enum ResetReason {
    ExternalWrite,
    Compacted,
    Stale,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum CollabEvent {
    Hello {
        #[ts(type = "number")]
        epoch: i64,
        #[ts(type = "number")]
        head: i64,
        #[ts(type = "number")]
        base_seq: i64,
        permission: OfficePermission,
        you: CollabParticipant,
        roster: Vec<CollabParticipant>,
    },
    Op {
        #[ts(type = "number")]
        seq: i64,
        #[ts(type = "number")]
        base_seq: i64,
        client_op_id: String,
        connection: String,
        #[ts(type = "number")]
        user_id: i64,
        command: String,
        #[ts(type = "unknown")]
        params: Value,
    },
    Presence {
        participant: CollabParticipant,
    },
    Left {
        connection: String,
    },
    Role {
        permission: OfficePermission,
    },
    Revoked,
    Reset {
        #[ts(type = "number")]
        epoch: i64,
        reason: ResetReason,
    },
    SnapshotDue {
        #[ts(type = "number")]
        up_to_seq: i64,
    },
    Throttled {
        #[ts(type = "number")]
        retry_after_ms: i64,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export_to = "api.ts")]
#[serde(rename_all = "camelCase")]
pub struct CheckpointStored {
    #[ts(type = "number")]
    pub epoch: i64,
    #[ts(type = "number")]
    pub up_to_seq: i64,
    pub revision: String,
}

pub fn export_editing_types(config: &ts_rs::Config) -> Result<(), ts_rs::ExportError> {
    SubmitOp::export_all(config)?;
    SubmitOps::export_all(config)?;
    Ack::export_all(config)?;
    Submitted::export_all(config)?;
    Focus::export_all(config)?;
    PresenceUpdate::export_all(config)?;
    CollabParticipant::export_all(config)?;
    ResetReason::export_all(config)?;
    CollabEvent::export_all(config)?;
    CheckpointStored::export_all(config)?;
    Ok(())
}
