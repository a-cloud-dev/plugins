use acloud_core::files::{Entry, Session};
use acloud_core::{Cloud, Error};
use bytes::Bytes;

use crate::http::Result;

pub const RUNNING_WINDOW_SECONDS: i64 = 900;

pub struct Storing<'a> {
    pub cloud: &'a Cloud,
    pub user_id: i64,
    pub client: String,
}

pub fn conflict() -> laravel::Error {
    laravel::abort_with(409, "revision_conflict")
}

pub async fn store(
    storing: &Storing<'_>,
    entry: &Entry,
    revision: &str,
    bytes: Vec<u8>,
    is_checkpoint: bool,
) -> Result<Entry> {
    let node_id = entry.node.id;
    let _transfer = storing
        .cloud
        .transfers
        .acquire(Some(storing.user_id), &storing.client)?;
    let limit = storing
        .cloud
        .files
        .upload_limit(storing.user_id, node_id)
        .await?;
    let stream = futures_util::stream::iter([Ok::<_, std::io::Error>(Bytes::from(bytes))]);
    let blob = match storing.cloud.files.blobs().store(stream, limit).await {
        Ok(blob) => blob,
        Err(error) => return Err(storing.cloud.files.name_quota(node_id, error).await.into()),
    };
    let session = Session {
        is_checkpoint,
        window_seconds: RUNNING_WINDOW_SECONDS,
    };
    match storing
        .cloud
        .files
        .save_node(storing.user_id, node_id, blob, revision, session)
        .await
    {
        Err(Error::Changed) => Err(conflict().into()),
        other => Ok(other?.entry),
    }
}
