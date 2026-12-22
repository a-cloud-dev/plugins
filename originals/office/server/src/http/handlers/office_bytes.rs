use acloud_api::{AdoptedBase, SavedOffice};
use acloud_core::{Cloud, Error};
use acloud_dav::ClientAddress;
use axum::Extension;
use axum::body::Bytes;
use laravel::prelude::*;

use super::file_content::client_of;
use crate::http::Result;
use crate::services::Office;
use crate::services::office::Remembered;
use crate::support::Account;
use crate::support::file_save::{self, Storing};
use crate::support::office as shared;
use crate::support::office_body::require_revision;
use crate::support::office_save::{Saving, conflict, require_editable};
use crate::support::views;

#[laravel::query]
pub struct Stored {
    pub revision: String,
    pub checkpoint: Option<u8>,
    pub connection: Option<String>,
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    Query(stored): Query<Stored>,
    cloud: Inject<Cloud>,
    office: Inject<Office>,
    address: Option<Extension<ClientAddress>>,
    body: Bytes,
) -> Result<Json<SavedOffice>> {
    require_revision(&stored.revision)?;
    let entry = cloud.files.find(account.user.id, id).await?;
    let kind = shared::kind_of(&entry).ok_or(Error::NotFound)?;
    if entry.node.etag != stored.revision {
        return Err(conflict().into());
    }
    let client = client_of(address);
    let saving = Saving {
        cloud: &cloud,
        office: &office,
        user_id: account.user.id,
        client: client.clone(),
    };
    require_editable(&saving, &entry, kind).await?;
    validate(&office, account.user.id, kind, &body).await?;
    let storing = Storing {
        cloud: &cloud,
        user_id: account.user.id,
        client,
    };
    let written = file_save::store(
        &storing,
        &entry,
        &stored.revision,
        body.to_vec(),
        stored.checkpoint == Some(1),
    )
    .await?;
    let adopted = match stored.connection {
        Some(_) => cloud
            .editing
            .adopt(id, &written.node.etag)
            .await?
            .map(|state| AdoptedBase {
                epoch: state.epoch,
                head: state.head,
                base_seq: state.base_seq,
            }),
        None => None,
    };
    Ok(Json(SavedOffice {
        file: views::file_entry(&written),
        revision: written.node.etag.clone(),
        kept: Vec::new(),
        id_map: std::collections::BTreeMap::new(),
        reload: false,
        adopted,
    }))
}

async fn validate(
    office: &Office,
    user_id: i64,
    kind: acloud_office::OfficeKind,
    body: &Bytes,
) -> Result<()> {
    if kind == acloud_office::OfficeKind::Pdf {
        return if body.starts_with(b"%PDF-") {
            Ok(())
        } else {
            Err(laravel::abort_with(422, "unreadable_file").into())
        };
    }
    let key = format!("upload-{}", laravel::str::random(24));
    let path = std::env::temp_dir().join(&key);
    tokio::fs::write(&path, body)
        .await
        .map_err(laravel::Error::from)?;
    let opened = office.opened(user_id, &path, &key, kind).await;
    let _ = tokio::fs::remove_file(&path).await;
    match opened {
        Ok(Remembered::Ok(meta)) if meta.read_only.is_none() && !shared::is_too_large(&meta) => {
            Ok(())
        }
        Ok(_) => Err(laravel::abort_with(422, "unreadable_file").into()),
        Err(error) => Err(shared::failure(&error)),
    }
}
