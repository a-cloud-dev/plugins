use acloud_core::files::Entry;
use acloud_core::iam::catalogue::OFFICE_EDIT;
use acloud_core::iam::{Kind as IamKind, Resource};
use acloud_core::{Cloud, Error};
use acloud_office::OfficeKind;

use crate::http::Result;
use crate::services::Office;
use crate::services::office::Remembered;
use crate::support::office as shared;

pub struct Saving<'a> {
    pub cloud: &'a Cloud,
    pub office: &'a Office,
    pub user_id: i64,
    pub client: String,
}

pub use super::file_save::conflict;

pub async fn require_editable(saving: &Saving<'_>, entry: &Entry, kind: OfficeKind) -> Result<()> {
    saving
        .cloud
        .iam
        .require(
            saving.user_id,
            OFFICE_EDIT,
            Resource {
                kind: IamKind::Node,
                id: entry.node.id,
            },
        )
        .await?;
    let blob = entry.node.blob.as_deref().ok_or(Error::NotFound)?;
    if entry.node.size == 0 || kind == OfficeKind::Pdf {
        return Ok(());
    }
    let path = saving.cloud.files.blobs().path(blob)?;
    match saving
        .office
        .opened(saving.user_id, &path, blob, kind)
        .await
        .map_err(|error| shared::failure(&error))?
    {
        Remembered::Ok(meta)
            if meta.read_only.is_some()
                || shared::is_too_large(&meta)
                || shared::is_macro_mismatch(&meta, &entry.name) =>
        {
            Err(laravel::abort_with(403, "read_only").into())
        }
        Remembered::Ok(_) => Ok(()),
        Remembered::Failed { .. } => Err(laravel::abort_with(403, "read_only").into()),
    }
}
