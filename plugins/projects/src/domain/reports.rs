use serde::Serialize;

use super::Projects;
use super::model::{Role, Sprint};
use crate::secret::unix_now;
use crate::{Error, Result};

const DAY: i64 = 86_400;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BurndownPoint {
    pub at: i64,
    pub remaining: f64,
    pub ideal: f64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FlowPoint {
    pub at: i64,
    pub todo: i64,
    pub progress: i64,
    pub done: i64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VelocityBar {
    pub sprint: String,
    pub committed: f64,
    pub completed: f64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CreatedResolved {
    pub at: i64,
    pub created: i64,
    pub resolved: i64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub sprint: Option<Sprint>,
    pub sprint_done: i64,
    pub sprint_open: i64,
    pub burndown: Vec<BurndownPoint>,
    pub flow: Vec<FlowPoint>,
    pub velocity: Vec<VelocityBar>,
    pub throughput: Vec<CreatedResolved>,
}

impl Projects {
    pub async fn report(
        &self,
        user: i64,
        project: i64,
        sprint: Option<i64>,
        days: i64,
    ) -> Result<Report> {
        self.require(user, project, Role::Viewer).await?;
        let days = days.clamp(7, 180);
        let today = unix_now().div_euclid(DAY) * DAY;
        let sprint: Option<Sprint> = sqlx::query_as(
            "SELECT id, project_id, name, goal, state, starts_at, ends_at, completed_at, committed_points, completed_points FROM sprints
             WHERE project_id = $1 AND ($2::bigint IS NULL OR id = $2) AND state <> 'planned'
             ORDER BY (state = 'active') DESC, id DESC LIMIT 1",
        )
        .bind(project)
        .bind(sprint)
        .fetch_optional(&self.db)
        .await?;
        let (sprint_done, sprint_open) = match &sprint {
            Some(sprint) => {
                sqlx::query_as(
                    "SELECT count(*) FILTER (WHERE s.category = 'done'), count(*) FILTER (WHERE s.category <> 'done')
                     FROM issues i JOIN statuses s ON s.id = i.status_id WHERE i.sprint_id = $1",
                )
                .bind(sprint.id)
                .fetch_one(&self.db)
                .await?
            }
            None => (0, 0),
        };
        let burndown = match &sprint {
            Some(sprint) => self.burndown(sprint, today).await?,
            None => Vec::new(),
        };
        let velocity = sqlx::query_as::<_, (String, Option<f64>, Option<f64>)>(
            "SELECT name, committed_points, completed_points FROM (
                SELECT id, name, committed_points, completed_points FROM sprints WHERE project_id = $1 AND state = 'closed' ORDER BY id DESC LIMIT 8
             ) s ORDER BY id",
        )
        .bind(project)
        .fetch_all(&self.db)
        .await?
        .into_iter()
        .map(|(sprint, committed, completed)| VelocityBar { sprint, committed: committed.unwrap_or(0.0), completed: completed.unwrap_or(0.0) })
        .collect();
        Ok(Report {
            burndown,
            flow: self.flow(project, today, days).await?,
            throughput: self.throughput(project, today, days).await?,
            sprint,
            sprint_done,
            sprint_open,
            velocity,
        })
    }

    async fn burndown(&self, sprint: &Sprint, today: i64) -> Result<Vec<BurndownPoint>> {
        let (Some(start), Some(end)) = (sprint.starts_at, sprint.ends_at) else {
            return Err(Error::NotFound);
        };
        let first = start.div_euclid(DAY) * DAY;
        let last = (sprint.completed_at.unwrap_or(end).max(end)).div_euclid(DAY) * DAY;
        let until = last.min(today);
        let scope: f64 =
            sqlx::query_scalar("SELECT COALESCE(sum(points), 0) FROM issues WHERE sprint_id = $1")
                .bind(sprint.id)
                .fetch_one(&self.db)
                .await?;
        let committed = sprint.committed_points.unwrap_or(scope).max(scope);
        let done: Vec<(i64, f64)> = sqlx::query_as(
            "SELECT resolved_at, COALESCE(points, 0) FROM issues WHERE sprint_id = $1 AND resolved_at IS NOT NULL",
        )
        .bind(sprint.id)
        .fetch_all(&self.db)
        .await?;
        let span = ((end.div_euclid(DAY) * DAY - first) / DAY).max(1) as f64;
        let mut points = Vec::new();
        let mut day = first;
        while day <= until && points.len() < 400 {
            let finished: f64 = done
                .iter()
                .filter(|(at, _)| *at < day + DAY)
                .map(|(_, p)| p)
                .sum();
            let elapsed = ((day - first) / DAY) as f64;
            points.push(BurndownPoint {
                at: day,
                remaining: (scope - finished).max(0.0),
                ideal: (committed * (1.0 - elapsed / span)).max(0.0),
            });
            day += DAY;
        }
        Ok(points)
    }

    async fn flow(&self, project: i64, today: i64, days: i64) -> Result<Vec<FlowPoint>> {
        let rows: Vec<(i64, String, i64)> = sqlx::query_as(
            "SELECT g.day, l.category, count(*) FROM generate_series($2::bigint, $3::bigint, 86400) AS g(day)
             JOIN LATERAL (
                SELECT DISTINCT ON (s.issue_id) s.issue_id, s.category FROM issue_status_log s JOIN issues i ON i.id = s.issue_id
                WHERE i.project_id = $1 AND s.at < g.day + 86400 ORDER BY s.issue_id, s.at DESC, s.id DESC
             ) l ON TRUE GROUP BY g.day, l.category ORDER BY g.day",
        )
        .bind(project)
        .bind(today - (days - 1) * DAY)
        .bind(today)
        .fetch_all(&self.db)
        .await?;
        let mut series: Vec<FlowPoint> = (0..days)
            .map(|n| FlowPoint {
                at: today - (days - 1 - n) * DAY,
                todo: 0,
                progress: 0,
                done: 0,
            })
            .collect();
        for (day, category, count) in rows {
            if let Some(point) = series.iter_mut().find(|p| p.at == day) {
                match category.as_str() {
                    "todo" => point.todo = count,
                    "progress" => point.progress = count,
                    _ => point.done = count,
                }
            }
        }
        Ok(series)
    }

    async fn throughput(
        &self,
        project: i64,
        today: i64,
        days: i64,
    ) -> Result<Vec<CreatedResolved>> {
        let rows: Vec<(i64, i64, i64)> = sqlx::query_as(
            "SELECT g.day,
                    (SELECT count(*) FROM issues WHERE project_id = $1 AND created_at >= g.day AND created_at < g.day + 86400),
                    (SELECT count(*) FROM issues WHERE project_id = $1 AND resolved_at >= g.day AND resolved_at < g.day + 86400)
             FROM generate_series($2::bigint, $3::bigint, 86400) AS g(day) ORDER BY g.day",
        )
        .bind(project)
        .bind(today - (days - 1) * DAY)
        .bind(today)
        .fetch_all(&self.db)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(at, created, resolved)| CreatedResolved {
                at,
                created,
                resolved,
            })
            .collect())
    }
}
