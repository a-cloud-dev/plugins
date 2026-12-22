use acloud_api as api;
use acloud_core::{Cloud, Error};
use acloud_dav::ClientAddress;
use axum::Extension;
use axum::body::Bytes;
use laravel::prelude::*;

use super::file_content::client_of;
use crate::http::{Failure, Result};
use crate::support::Account;
use crate::support::file_save::{self, Storing};

#[laravel::query]
#[serde(rename_all = "camelCase")]
pub struct Position {
    epoch: i64,
    up_to_seq: i64,
    revision: String,
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    Query(position): Query<Position>,
    cloud: Inject<Cloud>,
    address: Option<Extension<ClientAddress>>,
    bytes: Bytes,
) -> Result<Json<api::CheckpointStored>> {
    if bytes.is_empty() {
        return Err(Failure::invalid("body", "required"));
    }
    let access = cloud.editing.require_edit(account.user.id, id).await?;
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
    let storing = Storing {
        cloud: &cloud,
        user_id: account.user.id,
        client: client_of(address),
    };
    let stored = file_save::store(
        &storing,
        &access.entry,
        &position.revision,
        bytes.to_vec(),
        true,
    )
    .await;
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
