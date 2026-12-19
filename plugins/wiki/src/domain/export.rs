use serde_json::Value;
use sqlx::FromRow;

use super::Wiki;
use super::model::Role;
use crate::Result;

pub const MAX_EXPORT_PAGES: i64 = 200;

#[derive(Clone, Debug, FromRow)]
pub struct ExportPage {
    pub id: i64,
    pub title: String,
    pub depth: i32,
    pub doc: Value,
}

impl Wiki {
    pub async fn space_export(&self, user: i64, space: i64) -> Result<Vec<ExportPage>> {
        self.require_space(space, user, Role::View).await?;
        Ok(sqlx::query_as(
            "WITH RECURSIVE tree AS (
                 SELECT p.id, p.title, p.published_version, 0 AS depth, ARRAY[p.position, p.id] AS path
                 FROM wiki_pages p
                 WHERE p.space_id = $2 AND p.parent_id IS NULL AND p.state = 'current'
                 UNION ALL
                 SELECT c.id, c.title, c.published_version, t.depth + 1, t.path || ARRAY[c.position, c.id]
                 FROM wiki_pages c JOIN tree t ON c.parent_id = t.id
                 WHERE c.state = 'current'
             )
             SELECT t.id, t.title, t.depth, v.doc
             FROM tree t JOIN wiki_versions v ON v.id = t.published_version
             WHERE wiki_page_role(t.id, $1) > 0
             ORDER BY t.path
             LIMIT $3",
        )
        .bind(user)
        .bind(space)
        .bind(MAX_EXPORT_PAGES)
        .fetch_all(&self.db)
        .await?)
    }
}
