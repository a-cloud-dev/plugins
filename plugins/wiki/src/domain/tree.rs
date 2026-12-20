use super::Wiki;
use super::model::{PageNode, Role, TrashEntry};
use crate::Result;

const NODE: &str = "p.id, p.space_id, p.parent_id, p.title, p.emoji, p.position,
    EXISTS (SELECT 1 FROM wiki_pages c WHERE c.parent_id = p.id AND c.state = 'current' AND wiki_page_role(c.id, $1) > 0) AS has_children,
    p.published_version IS NOT NULL AS published";

impl Wiki {
    pub async fn children(
        &self,
        user: i64,
        space: i64,
        parent: Option<i64>,
    ) -> Result<Vec<PageNode>> {
        self.require_space(space, user, Role::View).await?;
        Ok(sqlx::query_as(&format!(
            "SELECT {NODE} FROM wiki_pages p
             WHERE p.space_id = $2 AND p.parent_id IS NOT DISTINCT FROM $3 AND p.state = 'current'
               AND wiki_page_role(p.id, $1) > 0
             ORDER BY p.position, p.id"
        ))
        .bind(user)
        .bind(space)
        .bind(parent)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn ancestors(&self, user: i64, page: i64) -> Result<Vec<PageNode>> {
        self.require_page(page, user, Role::View).await?;
        Ok(sqlx::query_as(&format!(
            "WITH RECURSIVE up AS (
                 SELECT id, parent_id, 0 AS depth FROM wiki_pages WHERE id = $2
                 UNION ALL SELECT p.id, p.parent_id, up.depth + 1 FROM wiki_pages p JOIN up ON p.id = up.parent_id)
             SELECT {NODE} FROM wiki_pages p JOIN up ON up.id = p.id
             WHERE up.depth > 0 AND wiki_page_role(p.id, $1) > 0
             ORDER BY up.depth DESC"
        ))
        .bind(user)
        .bind(page)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn open_tree(
        &self,
        user: i64,
        space: i64,
        open: Option<i64>,
    ) -> Result<Vec<PageNode>> {
        let mut nodes = self.children(user, space, None).await?;
        let Some(open) = open else {
            return Ok(nodes);
        };
        let mut parents: Vec<i64> = self
            .ancestors(user, open)
            .await?
            .iter()
            .map(|n| n.id)
            .collect();
        parents.push(open);
        for parent in parents {
            nodes.extend(self.children(user, space, Some(parent)).await?);
        }
        Ok(nodes)
    }

    pub async fn removed_pages(
        &self,
        user: i64,
        space: i64,
        state: &str,
    ) -> Result<Vec<TrashEntry>> {
        self.require_space(space, user, Role::Edit).await?;
        Ok(sqlx::query_as(
            "SELECT p.id, p.title, p.emoji, p.state, p.state_at
             FROM wiki_pages p
             WHERE p.space_id = $2 AND p.state = $3 AND wiki_page_role(p.id, $1) >= 3
               AND NOT EXISTS (SELECT 1 FROM wiki_pages q WHERE q.id = p.parent_id AND q.state = p.state AND q.state_at = p.state_at)
             ORDER BY p.state_at DESC",
        )
        .bind(user)
        .bind(space)
        .bind(state)
        .fetch_all(&self.db)
        .await?)
    }
}
