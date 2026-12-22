use std::collections::HashMap;

use acloud_api as api;
use acloud_core::editing::Since;
use acloud_core::{Cloud, Error};
use acloud_dav::ClientAddress;
use acloud_office::EditorOp;
use axum::Extension;
use laravel::prelude::*;

use super::file_content::client_of;
use crate::http::{Failure, Result};
use crate::services::Office;
use crate::support::Account;
use crate::support::file_save::{self, Storing};
use crate::support::office as shared;
use crate::support::office_save::{Saving, require_editable};

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct Position {
    epoch: i64,
    up_to_seq: i64,
    revision: String,
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    Query(position): Query<Position>,
    cloud: Inject<Cloud>,
    office: Inject<Office>,
    address: Option<Extension<ClientAddress>>,
) -> Result<Json<api::CheckpointStored>> {
    let access = cloud.editing.require_edit(account.user.id, id).await?;
    let Some(kind) = shared::kind_of(&access.entry) else {
        return Err(Failure::invalid("kind", "unsupported"));
    };
    let saving = Saving {
        cloud: &cloud,
        office: &office,
        user_id: account.user.id,
        client: client_of(address.clone()),
    };
    require_editable(&saving, &access.entry, kind).await?;
    if access.entry.node.etag != position.revision {
        return Err(file_save::conflict().into());
    }
    cloud.editing.sync(id, &access.entry.node.etag).await?;
    let checkpoint = match cloud
        .editing
        .begin_checkpoint(id, position.epoch, position.up_to_seq, &position.revision)
        .await
    {
        Err(Error::Changed) => return Err(file_save::conflict().into()),
        other => other?,
    };
    let produced = replay(&cloud, &office, account.user.id, &access.entry, &position).await;
    let bytes = match produced {
        Ok(bytes) => bytes,
        Err(failure) => {
            cloud.editing.abort_checkpoint(id).await?;
            return Err(failure);
        }
    };
    let storing = Storing {
        cloud: &cloud,
        user_id: account.user.id,
        client: client_of(address),
    };
    let stored = file_save::store(&storing, &access.entry, &position.revision, bytes, true).await;
    let written = match stored {
        Ok(written) => written,
        Err(failure) => {
            cloud.editing.abort_checkpoint(id).await?;
            return Err(failure);
        }
    };
    cloud
        .editing
        .attach_checkpoint(id, checkpoint, &written.node.etag)
        .await?;
    Ok(Json(api::CheckpointStored {
        epoch: checkpoint.epoch,
        up_to_seq: checkpoint.up_to_seq,
        revision: written.node.etag,
    }))
}

async fn replay(
    cloud: &Cloud,
    office: &Office,
    user_id: i64,
    entry: &acloud_core::files::Entry,
    position: &Position,
) -> Result<Vec<u8>> {
    let id = entry.node.id;
    let state = cloud.editing.state(id).await?.ok_or(Error::NotFound)?;
    let count = position.up_to_seq - state.base_seq;
    let since = cloud
        .editing
        .since(id, position.epoch, state.base_seq, count)
        .await?;
    let Since::Ops(log) = since else {
        return Err(file_save::conflict().into());
    };
    let log: Vec<_> = log
        .into_iter()
        .filter(|op| op.seq <= position.up_to_seq)
        .collect();
    let users: Vec<i64> = log.iter().map(|op| op.user_id).collect();
    let names: HashMap<i64, String> = cloud
        .chat
        .display_names(&users)
        .await?
        .into_iter()
        .collect();
    let ops: Vec<EditorOp> = log
        .into_iter()
        .map(|op| EditorOp {
            seq: op.seq,
            base_seq: op.base_seq,
            name: names.get(&op.user_id).cloned().unwrap_or_default(),
            author: op.connection,
            command: op.command,
            params: op.params,
        })
        .collect();
    let kind = shared::kind_of(entry).ok_or(Error::NotFound)?;
    let blob = entry.node.blob.as_deref().ok_or(Error::NotFound)?;
    let original = cloud.files.blobs().path(blob)?;
    office
        .checkpoint(user_id, kind, &original, &ops)
        .await
        .map_err(|error| shared::failure(&error))
}
