use bytes::Bytes;
use futures_util::Stream;
use tokio::io::AsyncReadExt;

use super::Wiki;
use super::model::{Attachment, Role};
use crate::blobs::LOCK_BLOB;
use crate::pipeline::BlobStream;
use crate::secret::unix_now;
use crate::{Error, Result};

pub const MAX_ATTACHMENT_BYTES: i64 = 25 * 1024 * 1024;
const MAX_PER_PAGE: i64 = 200;
const OCTET_STREAM: &str = "application/octet-stream";
const COLUMNS: &str = "id, page_id, owner_id, name, mime, size, blob, created_at";

pub const COVER_PREFIX: &str = "attachment:";

const INLINE_IMAGES: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

pub fn is_inline_image(mime: &str) -> bool {
    INLINE_IMAGES.contains(&mime)
}

fn matches_signature(mime: &str, head: &[u8]) -> bool {
    match mime {
        "image/png" => head.starts_with(b"\x89PNG\r\n\x1a\n"),
        "image/jpeg" => head.starts_with(&[0xff, 0xd8, 0xff]),
        "image/gif" => head.starts_with(b"GIF87a") || head.starts_with(b"GIF89a"),
        "image/webp" => head.len() >= 12 && &head[..4] == b"RIFF" && &head[8..12] == b"WEBP",
        _ => true,
    }
}

fn clean_name(name: &str) -> Result<String> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let cleaned: String = base
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '"' | '<' | '>' | ':' | '|' | '?' | '*'))
        .take(200)
        .collect();
    let cleaned = cleaned.trim().to_owned();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        return Err(Error::invalid("name", "give the file a name"));
    }
    Ok(cleaned)
}

fn clean_mime(mime: &str) -> String {
    let essence = mime
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let valid = essence.len() <= 100
        && essence.split_once('/').is_some_and(|(kind, sub)| {
            !kind.is_empty()
                && !sub.is_empty()
                && essence
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"/+-._".contains(&b))
        });
    if valid {
        essence
    } else {
        OCTET_STREAM.to_owned()
    }
}

impl Wiki {
    pub async fn store_attachment<S, E>(
        &self,
        user: i64,
        page: i64,
        name: &str,
        mime: &str,
        chunks: S,
    ) -> Result<Attachment>
    where
        S: Stream<Item = std::result::Result<Bytes, E>>,
        E: Into<Box<dyn std::error::Error + Send + Sync>>,
    {
        self.require_editable(page, user).await?;
        let name = clean_name(name)?;
        let count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM wiki_attachments WHERE page_id = $1")
                .bind(page)
                .fetch_one(&self.db)
                .await?;
        if count >= MAX_PER_PAGE {
            return Err(Error::invalid("page", "too many attachments on this page"));
        }
        let stored = self.blobs.store(chunks, Some(MAX_ATTACHMENT_BYTES)).await?;
        let mime = self.verified_mime(&stored.hash, clean_mime(mime)).await?;
        let mut tx = self.db.begin().await?;
        sqlx::query(LOCK_BLOB)
            .bind(&stored.hash)
            .fetch_one(&mut *tx)
            .await?;
        let attachment = sqlx::query_as(&format!(
            "INSERT INTO wiki_attachments (page_id, owner_id, name, mime, size, blob, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING {COLUMNS}"
        ))
        .bind(page)
        .bind(user)
        .bind(&name)
        .bind(&mime)
        .bind(stored.size)
        .bind(&stored.hash)
        .bind(unix_now())
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(attachment)
    }

    async fn verified_mime(&self, hash: &str, mime: String) -> Result<String> {
        if !is_inline_image(&mime) {
            return Ok(mime);
        }
        let mut head = Vec::with_capacity(12);
        self.blobs
            .open_blob(hash)
            .await?
            .take(12)
            .read_to_end(&mut head)
            .await?;
        Ok(if matches_signature(&mime, &head) {
            mime
        } else {
            OCTET_STREAM.to_owned()
        })
    }

    pub async fn attachments(&self, user: i64, page: i64) -> Result<Vec<Attachment>> {
        self.require_page(page, user, Role::View).await?;
        Ok(sqlx::query_as(&format!(
            "SELECT {COLUMNS} FROM wiki_attachments WHERE page_id = $1 ORDER BY id"
        ))
        .bind(page)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn attachment(&self, user: i64, id: i64) -> Result<Attachment> {
        let found: Attachment = sqlx::query_as(&format!(
            "SELECT {COLUMNS} FROM wiki_attachments WHERE id = $1"
        ))
        .bind(id)
        .fetch_one(&self.db)
        .await?;
        self.require_page(found.page_id, user, Role::View).await?;
        Ok(found)
    }

    pub async fn read_attachment(&self, attachment: &Attachment) -> Result<BlobStream> {
        let length = u64::try_from(attachment.size).unwrap_or_default();
        self.blobs.read(&attachment.blob, 0, length).await
    }

    pub async fn delete_attachment(&self, user: i64, id: i64) -> Result<()> {
        let found: Attachment = sqlx::query_as(&format!(
            "SELECT {COLUMNS} FROM wiki_attachments WHERE id = $1"
        ))
        .bind(id)
        .fetch_one(&self.db)
        .await?;
        self.require_editable(found.page_id, user).await?;
        let mut tx = self.db.begin().await?;
        sqlx::query("DELETE FROM wiki_attachments WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        sqlx::query("UPDATE wiki_pages SET cover = '' WHERE id = $1 AND cover = $2")
            .bind(found.page_id)
            .bind(format!("{COVER_PREFIX}{id}"))
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(())
    }

    pub(super) async fn require_cover(&self, page: i64, cover: &str) -> Result<()> {
        let Some(id) = cover.strip_prefix(COVER_PREFIX) else {
            return Ok(());
        };
        let valid: bool = match id.parse::<i64>() {
            Ok(id) => {
                sqlx::query_scalar(
                    "SELECT EXISTS (SELECT 1 FROM wiki_attachments WHERE id = $1 AND page_id = $2 AND mime = ANY($3))",
                )
                .bind(id)
                .bind(page)
                .bind(INLINE_IMAGES.map(String::from).to_vec())
                .fetch_one(&self.db)
                .await?
            }
            Err(_) => false,
        };
        if valid {
            Ok(())
        } else {
            Err(Error::invalid(
                "cover",
                "pick an image attached to this page",
            ))
        }
    }

    pub(super) async fn copy_attachments(&self, from: i64, to: i64) -> Result<Vec<(i64, i64)>> {
        let ids: Vec<i64> =
            sqlx::query_scalar("SELECT id FROM wiki_attachments WHERE page_id = $1 ORDER BY id")
                .bind(from)
                .fetch_all(&self.db)
                .await?;
        let mut pairs = Vec::with_capacity(ids.len());
        for id in ids {
            let copy: i64 = sqlx::query_scalar(
                "INSERT INTO wiki_attachments (page_id, owner_id, name, mime, size, blob, created_at)
                 SELECT $2, owner_id, name, mime, size, blob, created_at FROM wiki_attachments WHERE id = $1
                 RETURNING id",
            )
            .bind(id)
            .bind(to)
            .fetch_one(&self.db)
            .await?;
            pairs.push((id, copy));
        }
        Ok(pairs)
    }
}
