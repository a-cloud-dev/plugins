use serde::Serialize;

use super::Projects;
use super::model::Role;
use crate::secret::unix_now;
use crate::{Error, Result};

const MAX_MINUTES: i32 = 1440;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Worklog {
    pub id: i64,
    pub user_id: Option<i64>,
    pub user_name: Option<String>,
    pub minutes: i32,
    pub worked_on: String,
    pub note: String,
}

impl Projects {
    pub async fn worklogs(&self, issue: i64) -> Result<Vec<Worklog>> {
        Ok(sqlx::query_as(
            "SELECT w.id, w.user_id, u.display_name AS user_name, w.minutes, w.worked_on, w.note
             FROM issue_worklogs w LEFT JOIN users u ON u.id = w.user_id
             WHERE w.issue_id = $1 ORDER BY w.worked_on DESC, w.id DESC LIMIT 200",
        )
        .bind(issue)
        .fetch_all(&self.db)
        .await?)
    }

    pub(crate) async fn worklog_summary(&self, issue: i64) -> Result<(Vec<Worklog>, i64)> {
        let logs = self.worklogs(issue).await?;
        let total = logs.iter().map(|log| i64::from(log.minutes)).sum();
        Ok((logs, total))
    }

    pub async fn add_worklog(
        &self,
        user: i64,
        issue: i64,
        minutes: i32,
        worked_on: Option<&str>,
        note: &str,
    ) -> Result<()> {
        self.issue_access(user, issue, Role::Member).await?;
        if !(1..=MAX_MINUTES).contains(&minutes) {
            return Err(Error::invalid(
                "minutes",
                "log between 1 minute and 24 hours",
            ));
        }
        if worked_on.is_some_and(|day| !super::issue_write::valid_date(day)) {
            return Err(Error::invalid("workedOn", "use YYYY-MM-DD"));
        }
        if note.chars().count() > 500 {
            return Err(Error::invalid("note", "up to 500 characters"));
        }
        let now = unix_now();
        let mut tx = self.db.begin().await?;
        sqlx::query(
            "INSERT INTO issue_worklogs (issue_id, user_id, minutes, worked_on, note, created_at)
             VALUES ($1, $2, $3, COALESCE($4, to_char(to_timestamp($6) AT TIME ZONE 'UTC', 'YYYY-MM-DD')), $5, $6)",
        )
        .bind(issue)
        .bind(user)
        .bind(minutes)
        .bind(worked_on)
        .bind(note.trim())
        .bind(now)
        .execute(&mut *tx)
        .await?;
        sqlx::query(
            "UPDATE issues SET remaining_estimate = CASE WHEN remaining_estimate IS NULL THEN NULL ELSE GREATEST(remaining_estimate - $2, 0) END, updated_at = $3 WHERE id = $1",
        )
        .bind(issue)
        .bind(minutes)
        .bind(now)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn delete_worklog(&self, user: i64, id: i64) -> Result<()> {
        let found: Option<(i64, Option<i64>)> =
            sqlx::query_as("SELECT issue_id, user_id FROM issue_worklogs WHERE id = $1")
                .bind(id)
                .fetch_optional(&self.db)
                .await?;
        let (issue, author) = found.ok_or(Error::NotFound)?;
        let (_, role) = self.issue_access(user, issue, Role::Member).await?;
        if author != Some(user) && role < Role::Admin {
            return Err(Error::Forbidden);
        }
        sqlx::query("DELETE FROM issue_worklogs WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
