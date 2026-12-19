use super::Projects;
use super::activity;
use super::model::{IssueDetail, Role};
use super::patch::{diff_and_log, snapshot};
use super::rank;
use crate::secret::unix_now;
use crate::{Error, Result};

pub fn valid_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return false;
    }
    let part = |range: std::ops::Range<usize>| text.get(range).and_then(|s| s.parse::<u32>().ok());
    matches!((part(0..4), part(5..7), part(8..10)), (Some(y), Some(m), Some(d)) if y >= 1970 && (1..=12).contains(&m) && (1..=31).contains(&d))
}

pub fn clean_labels(labels: &[String]) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for label in labels {
        let label = label.trim();
        if label.is_empty() {
            continue;
        }
        if label.chars().count() > 40 || label.chars().any(char::is_whitespace) {
            return Err(Error::invalid(
                "labels",
                "a label has at most 40 characters and no spaces",
            ));
        }
        if !out.iter().any(|l| l.eq_ignore_ascii_case(label)) {
            out.push(label.to_owned());
        }
    }
    if out.len() > 20 {
        return Err(Error::invalid("labels", "use at most 20 labels"));
    }
    Ok(out)
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveTo {
    pub status_id: Option<i64>,
    pub sprint_id: Option<Option<i64>>,
    pub before_id: Option<i64>,
    pub after_id: Option<i64>,
}

async fn enter_status(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    project: i64,
    id: i64,
    current: i64,
    status: i64,
    now: i64,
) -> Result<()> {
    let allowed: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM transitions WHERE project_id = $1 AND to_status_id = $3
                        AND (from_status_id IS NULL OR from_status_id = $2))",
    )
    .bind(project)
    .bind(current)
    .bind(status)
    .fetch_one(&mut **tx)
    .await?;
    if !allowed {
        return Err(Error::invalid("status", "this transition is not allowed"));
    }
    let moved = sqlx::query(
        "UPDATE issues i SET status_id = s.id, updated_at = $3,
            resolved_at = CASE WHEN s.category = 'done' THEN COALESCE(i.resolved_at, $3) END,
            resolution = CASE WHEN s.category = 'done' THEN COALESCE(i.resolution, 'Done') END
         FROM statuses s WHERE i.id = $1 AND s.id = $2 AND s.project_id = i.project_id",
    )
    .bind(id)
    .bind(status)
    .bind(now)
    .execute(&mut **tx)
    .await?;
    if moved.rows_affected() == 0 {
        return Err(Error::invalid("status", "unknown status"));
    }
    activity::status_entered(tx, id, status).await?;
    Ok(())
}

impl Projects {
    pub async fn transition(&self, user: i64, id: i64, to_status: i64) -> Result<IssueDetail> {
        self.move_issue(
            user,
            id,
            &MoveTo {
                status_id: Some(to_status),
                ..MoveTo::default()
            },
        )
        .await
    }

    pub async fn move_issue(&self, user: i64, id: i64, target: &MoveTo) -> Result<IssueDetail> {
        let (project, _) = self.issue_access(user, id, Role::Member).await?;
        if let Some(Some(sprint)) = target.sprint_id {
            self.check_sprint(project, sprint).await?;
        }
        let mut tx = self.db.begin().await?;
        sqlx::query_scalar::<_, i64>("SELECT id FROM projects WHERE id = $1 FOR UPDATE")
            .bind(project)
            .fetch_one(&mut *tx)
            .await?;
        self.lock_issue(&mut tx, id).await?;
        let before = snapshot(&mut tx, id).await?;
        let (current, current_rank): (i64, String) =
            sqlx::query_as("SELECT status_id, rank FROM issues WHERE id = $1")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        let now = unix_now();
        self.place(&mut tx, project, id, target, (current, &current_rank), now)
            .await?;
        diff_and_log(&mut tx, id, user, &before).await?;
        let watchers = activity::watcher_ids(&mut tx, id).await?;
        activity::notify(&mut tx, id, user, "changed", &watchers).await?;
        tx.commit().await?;
        self.issue(user, id).await
    }

    async fn place(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        project: i64,
        id: i64,
        target: &MoveTo,
        (current, current_rank): (i64, &str),
        now: i64,
    ) -> Result<()> {
        if let Some(status) = target.status_id.filter(|status| *status != current) {
            enter_status(tx, project, id, current, status, now).await?;
        }
        if let Some(sprint) = target.sprint_id {
            sqlx::query("UPDATE issues SET sprint_id = $2, updated_at = $3 WHERE id = $1")
                .bind(id)
                .bind(sprint)
                .bind(now)
                .execute(&mut **tx)
                .await?;
        }
        if target.before_id.is_none() && target.after_id.is_none() {
            return Ok(());
        }
        let new_rank = self.rank_between(tx, project, id, target).await?;
        if new_rank != current_rank {
            sqlx::query("UPDATE issues SET rank = $2, updated_at = $3 WHERE id = $1")
                .bind(id)
                .bind(new_rank)
                .bind(now)
                .execute(&mut **tx)
                .await?;
        }
        Ok(())
    }

    async fn rank_between(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        project: i64,
        id: i64,
        target: &MoveTo,
    ) -> Result<String> {
        let low = match target.after_id {
            Some(other) => self.rank_of(tx, project, id, other).await?,
            None => None,
        };
        let high = match target.before_id {
            Some(other) => self.rank_of(tx, project, id, other).await?,
            None => None,
        };
        if (target.after_id.is_some() && low.is_none())
            || (target.before_id.is_some() && high.is_none())
        {
            return Err(Error::invalid("rank", "unknown neighbour"));
        }
        let (low, high) = match (low, high) {
            (Some(low), None) => {
                let next = sqlx::query_scalar(
                    "SELECT min(rank) FROM issues WHERE project_id = $1 AND id <> $2 AND rank > $3",
                )
                .bind(project)
                .bind(id)
                .bind(&low)
                .fetch_one(&mut **tx)
                .await?;
                (Some(low), next)
            }
            (None, Some(high)) => {
                let previous = sqlx::query_scalar(
                    "SELECT max(rank) FROM issues WHERE project_id = $1 AND id <> $2 AND rank < $3",
                )
                .bind(project)
                .bind(id)
                .bind(&high)
                .fetch_one(&mut **tx)
                .await?;
                (previous, Some(high))
            }
            both => both,
        };
        let ordered = match (&low, &high) {
            (Some(low), Some(high)) if low >= high => Some(rank::between(Some(low), None)),
            _ => None,
        };
        Ok(ordered.unwrap_or_else(|| rank::between(low.as_deref(), high.as_deref())))
    }

    async fn rank_of(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        project: i64,
        id: i64,
        other: i64,
    ) -> Result<Option<String>> {
        Ok(sqlx::query_scalar(
            "SELECT rank FROM issues WHERE id = $1 AND project_id = $2 AND id <> $3",
        )
        .bind(other)
        .bind(project)
        .bind(id)
        .fetch_optional(&mut **tx)
        .await?)
    }

    pub async fn delete_issue(&self, user: i64, id: i64) -> Result<()> {
        self.issue_access(user, id, Role::Admin).await?;
        sqlx::query("DELETE FROM issues WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
