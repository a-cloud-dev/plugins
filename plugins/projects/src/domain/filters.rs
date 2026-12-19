use serde::Serialize;

use super::Projects;
use super::query;
use crate::secret::unix_now;
use crate::{Error, Result};

#[derive(Clone, Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Filter {
    pub id: i64,
    pub name: String,
    pub query: String,
    pub owner_id: i64,
    pub owner_name: String,
    pub mine: bool,
}

#[derive(Clone, Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FilterShare {
    pub id: i64,
    pub user_id: Option<i64>,
    pub group_id: Option<i64>,
    pub name: String,
}

impl Projects {
    pub async fn filters(&self, user: i64) -> Result<Vec<Filter>> {
        Ok(sqlx::query_as(
            "SELECT f.id, f.name, f.query, f.owner_id, u.display_name AS owner_name, f.owner_id = $1 AS mine
             FROM saved_filters f JOIN users u ON u.id = f.owner_id
             WHERE f.owner_id = $1 OR EXISTS (SELECT 1 FROM saved_filter_shares s WHERE s.filter_id = f.id
                AND (s.user_id = $1 OR s.group_id IN (SELECT group_id FROM group_members WHERE user_id = $1)))
             ORDER BY (f.owner_id = $1) DESC, lower(f.name) LIMIT 200",
        )
        .bind(user)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn save_filter(
        &self,
        user: i64,
        id: Option<i64>,
        name: &str,
        text: &str,
    ) -> Result<Filter> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 80 {
            return Err(Error::invalid("name", "use 1 to 80 characters"));
        }
        query::parse(text)?;
        let saved: i64 = match id {
            Some(id) => sqlx::query_scalar("UPDATE saved_filters SET name = $3, query = $4 WHERE id = $1 AND owner_id = $2 RETURNING id")
                .bind(id)
                .bind(user)
                .bind(name)
                .bind(text)
                .fetch_optional(&self.db)
                .await?
                .ok_or(Error::NotFound)?,
            None => sqlx::query_scalar("INSERT INTO saved_filters (owner_id, name, query, created_at) VALUES ($1, $2, $3, $4) RETURNING id")
                .bind(user)
                .bind(name)
                .bind(text)
                .bind(unix_now())
                .fetch_one(&self.db)
                .await?,
        };
        self.filters(user)
            .await?
            .into_iter()
            .find(|f| f.id == saved)
            .ok_or(Error::NotFound)
    }

    pub async fn delete_filter(&self, user: i64, id: i64) -> Result<()> {
        let done = sqlx::query("DELETE FROM saved_filters WHERE id = $1 AND owner_id = $2")
            .bind(id)
            .bind(user)
            .execute(&self.db)
            .await?;
        if done.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    pub async fn filter_shares(&self, user: i64, id: i64) -> Result<Vec<FilterShare>> {
        self.owned_filter(user, id).await?;
        Ok(sqlx::query_as(
            "SELECT s.id, s.user_id, s.group_id, COALESCE(u.display_name, g.name) AS name FROM saved_filter_shares s
             LEFT JOIN users u ON u.id = s.user_id LEFT JOIN groups g ON g.id = s.group_id WHERE s.filter_id = $1 ORDER BY s.id",
        )
        .bind(id)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn share_filter(
        &self,
        user: i64,
        id: i64,
        user_id: Option<i64>,
        group_id: Option<i64>,
    ) -> Result<()> {
        self.owned_filter(user, id).await?;
        if user_id.is_some() == group_id.is_some() {
            return Err(Error::invalid("grantee", "name a user or a group"));
        }
        sqlx::query(
            "INSERT INTO saved_filter_shares (filter_id, user_id, group_id)
             SELECT $1, $2, $3 WHERE EXISTS (SELECT 1 FROM users WHERE id = $2) OR EXISTS (SELECT 1 FROM groups WHERE id = $3)
             ON CONFLICT DO NOTHING",
        )
        .bind(id)
        .bind(user_id)
        .bind(group_id)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn unshare_filter(&self, user: i64, id: i64, share: i64) -> Result<()> {
        self.owned_filter(user, id).await?;
        sqlx::query("DELETE FROM saved_filter_shares WHERE id = $1 AND filter_id = $2")
            .bind(share)
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    async fn owned_filter(&self, user: i64, id: i64) -> Result<()> {
        let found: Option<i64> =
            sqlx::query_scalar("SELECT id FROM saved_filters WHERE id = $1 AND owner_id = $2")
                .bind(id)
                .bind(user)
                .fetch_optional(&self.db)
                .await?;
        found.map(|_| ()).ok_or(Error::NotFound)
    }
}
