use serde_json::Value;
use sqlx::{Postgres, Transaction};

use super::Wiki;
use super::model::{Role, VersionInfo, VersionView};
use super::text::{Extract, extract, repair_document};
use crate::secret::unix_now;
use crate::{Error, Result};

pub(super) async fn write_version(
    tx: &mut Transaction<'_, Postgres>,
    page: i64,
    author: i64,
    title: &str,
    doc: &Value,
    summary: &str,
) -> Result<(i32, Extract)> {
    sqlx::query_scalar::<_, i64>("SELECT id FROM wiki_pages WHERE id = $1 FOR UPDATE")
        .bind(page)
        .fetch_one(&mut **tx)
        .await?;
    let number: i32 = sqlx::query_scalar(
        "SELECT coalesce(max(number), 0) + 1 FROM wiki_versions WHERE page_id = $1",
    )
    .bind(page)
    .fetch_one(&mut **tx)
    .await?;
    let now = unix_now();
    let version: i64 = sqlx::query_scalar(
        "INSERT INTO wiki_versions (page_id, number, title, doc, author_id, created_at, summary)
         VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id",
    )
    .bind(page)
    .bind(number)
    .bind(title)
    .bind(doc)
    .bind(author)
    .bind(now)
    .bind(summary)
    .fetch_one(&mut **tx)
    .await?;
    let found = extract(doc);
    sqlx::query(
        "UPDATE wiki_pages SET title = $2, search_text = $3, published_version = $4,
         last_editor_id = $5, last_edited_at = $6, updated_at = $6 WHERE id = $1",
    )
    .bind(page)
    .bind(title)
    .bind(&found.text)
    .bind(version)
    .bind(author)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    sqlx::query("DELETE FROM wiki_links WHERE source_id = $1")
        .bind(page)
        .execute(&mut **tx)
        .await?;
    sqlx::query(
        "INSERT INTO wiki_links (source_id, target_id)
         SELECT $1, id FROM wiki_pages WHERE id = ANY($2) AND id <> $1",
    )
    .bind(page)
    .bind(&found.links)
    .execute(&mut **tx)
    .await?;
    Ok((number, found))
}

impl Wiki {
    pub async fn versions(&self, user: i64, page: i64) -> Result<Vec<VersionInfo>> {
        self.require_page(page, user, Role::View).await?;
        Ok(sqlx::query_as(
            "SELECT v.number, v.title, v.author_id, u.display_name AS author, v.created_at, v.summary
             FROM wiki_versions v LEFT JOIN users u ON u.id = v.author_id
             WHERE v.page_id = $1 ORDER BY v.number DESC",
        )
        .bind(page)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn version(&self, user: i64, page: i64, number: i32) -> Result<VersionView> {
        self.require_page(page, user, Role::View).await?;
        let info: Option<VersionInfo> = sqlx::query_as(
            "SELECT v.number, v.title, v.author_id, u.display_name AS author, v.created_at, v.summary
             FROM wiki_versions v LEFT JOIN users u ON u.id = v.author_id
             WHERE v.page_id = $1 AND v.number = $2",
        )
        .bind(page)
        .bind(number)
        .fetch_optional(&self.db)
        .await?;
        let mut doc: Value =
            sqlx::query_scalar("SELECT doc FROM wiki_versions WHERE page_id = $1 AND number = $2")
                .bind(page)
                .bind(number)
                .fetch_one(&self.db)
                .await?;
        repair_document(&mut doc);
        Ok(VersionView {
            info: info.ok_or(Error::NotFound)?,
            doc,
        })
    }

    pub async fn restore_version(&self, user: i64, page: i64, number: i32) -> Result<i32> {
        self.require_editable(page, user).await?;
        let old = self.version(user, page, number).await?;
        let summary = format!("restored:{number}");
        self.publish(
            user,
            page,
            Some(old.info.title),
            Some(old.doc),
            None,
            &summary,
        )
        .await
    }
}
