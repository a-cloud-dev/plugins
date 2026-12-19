use super::Wiki;
use super::model::Space;
use super::spaces::SPACE_COLUMNS;
use crate::{Error, Result};

impl Wiki {
    pub async fn space(&self, user: i64, id: i64) -> Result<Space> {
        let found: Option<Space> = sqlx::query_as(&format!(
            "SELECT {SPACE_COLUMNS} FROM wiki_spaces s WHERE s.id = $2 AND wiki_space_role(s.id, $1) > 0"
        ))
        .bind(user)
        .bind(id)
        .fetch_optional(&self.db)
        .await?;
        found.ok_or(Error::NotFound)
    }

    pub async fn space_by_key(&self, user: i64, key: &str) -> Result<Space> {
        let found: Option<Space> = sqlx::query_as(&format!(
            "SELECT {SPACE_COLUMNS} FROM wiki_spaces s WHERE s.key = upper($2) AND wiki_space_role(s.id, $1) > 0"
        ))
        .bind(user)
        .bind(key)
        .fetch_optional(&self.db)
        .await?;
        found.ok_or(Error::NotFound)
    }

    pub async fn spaces(&self, user: i64, query: &str, archived: bool) -> Result<Vec<Space>> {
        let pattern = format!("%{}%", query.trim().to_lowercase());
        Ok(sqlx::query_as(&format!(
            "SELECT {SPACE_COLUMNS} FROM wiki_spaces s
             WHERE wiki_space_role(s.id, $1) > 0 AND (s.state = 'archived') = $3
               AND (lower(s.name) LIKE $2 OR lower(s.key) LIKE $2 OR lower(s.description) LIKE $2)
             ORDER BY starred DESC, (s.kind = 'personal') DESC, lower(s.name)"
        ))
        .bind(user)
        .bind(pattern)
        .bind(archived)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn watch_space(&self, user: i64, space: i64, on: bool) -> Result<()> {
        self.space(user, space).await?;
        if on {
            sqlx::query("INSERT INTO wiki_space_watchers (space_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        } else {
            sqlx::query("DELETE FROM wiki_space_watchers WHERE space_id = $1 AND user_id = $2")
        }
        .bind(space)
        .bind(user)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn star_space(&self, user: i64, space: i64, starred: bool) -> Result<()> {
        self.space(user, space).await?;
        if starred {
            sqlx::query(
                "INSERT INTO wiki_stars (user_id, space_id, created_at) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
            )
            .bind(user)
            .bind(space)
            .bind(crate::secret::unix_now())
            .execute(&self.db)
            .await?;
        } else {
            sqlx::query("DELETE FROM wiki_stars WHERE user_id = $1 AND space_id = $2")
                .bind(user)
                .bind(space)
                .execute(&self.db)
                .await?;
        }
        Ok(())
    }
}
