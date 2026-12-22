use bytes::Bytes;
use futures_util::Stream;
use sqlx::FromRow;

use super::Chat;
use crate::blobs::LOCK_BLOB;
use crate::pipeline::BlobStream;
use crate::secret::{random_token, unix_now};
use crate::{Error, Result};

const MEDIA_ID_LENGTH: usize = 24;

#[derive(Clone, Debug, PartialEq, Eq, FromRow)]
pub struct Media {
    pub media_id: String,
    pub blob: String,
    pub owner_id: Option<i64>,
    pub content_type: String,
    pub filename: Option<String>,
    pub size: i64,
    pub created_at: i64,
}

const COLUMNS: &str = "media_id, blob, owner_id, content_type, filename, size, created_at";

impl Chat {
    pub async fn store_media<S, E>(
        &self,
        owner_id: i64,
        content_type: &str,
        filename: Option<&str>,
        chunks: S,
        limit: Option<i64>,
    ) -> Result<Media>
    where
        S: Stream<Item = std::result::Result<Bytes, E>>,
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        let stored = self.blobs.store(chunks, limit).await?;
        let mut tx = self.db.begin().await?;
        sqlx::query(LOCK_BLOB)
            .bind(&stored.hash)
            .fetch_one(&mut *tx)
            .await?;
        let media = sqlx::query_as(&format!(
            "INSERT INTO chat_media (media_id, blob, owner_id, content_type, filename, size, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING {COLUMNS}"
        ))
        .bind(random_token(MEDIA_ID_LENGTH))
        .bind(&stored.hash)
        .bind(owner_id)
        .bind(content_type.chars().take(255).collect::<String>())
        .bind(filename.map(|name| name.chars().take(255).collect::<String>()))
        .bind(stored.size)
        .bind(unix_now())
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(media)
    }

    pub async fn media(&self, media_id: &str) -> Result<Media> {
        Ok(sqlx::query_as(&format!(
            "SELECT {COLUMNS} FROM chat_media WHERE media_id = $1"
        ))
        .bind(media_id)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn read_media(&self, media: &Media, start: u64, length: u64) -> Result<BlobStream> {
        self.blobs.read(&media.blob, start, length).await
    }

    pub async fn delete_media(&self, media_id: &str) -> Result<()> {
        let removed = sqlx::query("DELETE FROM chat_media WHERE media_id = $1")
            .bind(media_id)
            .execute(&self.db)
            .await?;
        if removed.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    pub async fn media_bytes_of(&self, owner_id: i64) -> Result<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE(sum(size), 0)::bigint FROM chat_media WHERE owner_id = $1",
        )
        .bind(owner_id)
        .fetch_one(&self.db)
        .await?)
    }
}

impl Chat {
    pub async fn media_visible_to(&self, user_id: i64, media_id: &str) -> Result<bool> {
        let uri = format!("mxc://%/{media_id}");
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM chat_media m WHERE m.media_id = $2 AND (m.owner_id = $1 \
             OR EXISTS (SELECT 1 FROM chat_events e \
               JOIN chat_visibility_spans s ON s.room_id = e.room_id AND s.user_id = $1 \
                 AND e.stream_pos >= s.from_pos AND (s.to_pos IS NULL OR e.stream_pos <= s.to_pos) \
               WHERE e.content ->> 'url' LIKE $3 OR e.content -> 'file' ->> 'url' LIKE $3 \
                 OR e.content -> 'info' ->> 'thumbnail_url' LIKE $3)))",
        )
        .bind(user_id)
        .bind(media_id)
        .bind(uri)
        .fetch_one(&self.db)
        .await?)
    }
}
