use serde::Serialize;

use super::Projects;
use super::issue_read::ROW_SELECT;
use super::model::{Column, IssueRow, Role, Sprint};
use crate::Result;

const SPRINT_SELECT: &str = "SELECT id, project_id, name, goal, state, starts_at, ends_at, completed_at, committed_points, completed_points FROM sprints";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    pub columns: Vec<Column>,
    pub issues: Vec<IssueRow>,
    pub sprint: Option<Sprint>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Backlog {
    pub issues: Vec<IssueRow>,
    pub epics: Vec<IssueRow>,
    pub sprints: Vec<Sprint>,
}

impl Projects {
    pub async fn board(&self, user: i64, project: i64) -> Result<Board> {
        self.require(user, project, Role::Viewer).await?;
        let kind: String = sqlx::query_scalar("SELECT kind FROM projects WHERE id = $1")
            .bind(project)
            .fetch_one(&self.db)
            .await?;
        let sprint: Option<Sprint> = sqlx::query_as(&format!(
            "{SPRINT_SELECT} WHERE project_id = $1 AND state = 'active'"
        ))
        .bind(project)
        .fetch_optional(&self.db)
        .await?;
        let scrum = kind == "scrum";
        let issues = sqlx::query_as(&format!(
            "{ROW_SELECT} JOIN issue_types t ON t.id = i.type_id WHERE i.project_id = $1 AND t.level > 0
             AND (($2 AND i.sprint_id IS NOT DISTINCT FROM $3 AND $3::bigint IS NOT NULL)
                  OR (NOT $2 AND (i.resolved_at IS NULL OR i.resolved_at > $4)))
             ORDER BY i.rank, i.id LIMIT 1000"
        ))
        .bind(project)
        .bind(scrum)
        .bind(sprint.as_ref().map(|s| s.id))
        .bind(crate::secret::unix_now() - 14 * 86_400)
        .fetch_all(&self.db)
        .await?;
        Ok(Board {
            columns: self.columns(project).await?,
            issues,
            sprint,
        })
    }

    pub async fn backlog(&self, user: i64, project: i64) -> Result<Backlog> {
        self.require(user, project, Role::Viewer).await?;
        let issues = sqlx::query_as(&format!(
            "{ROW_SELECT} JOIN issue_types t ON t.id = i.type_id WHERE i.project_id = $1 AND t.level > 0
             AND (i.resolved_at IS NULL OR i.sprint_id IN (SELECT id FROM sprints WHERE project_id = $1 AND state = 'active'))
             ORDER BY i.rank, i.id LIMIT 2000"
        ))
        .bind(project)
        .fetch_all(&self.db)
        .await?;
        let epics = sqlx::query_as(&format!(
            "{ROW_SELECT} JOIN issue_types t ON t.id = i.type_id WHERE i.project_id = $1 AND t.level = 0 ORDER BY i.rank, i.id LIMIT 500"
        ))
        .bind(project)
        .fetch_all(&self.db)
        .await?;
        let sprints = sqlx::query_as(&format!(
            "{SPRINT_SELECT} WHERE project_id = $1 AND state <> 'closed' ORDER BY id"
        ))
        .bind(project)
        .fetch_all(&self.db)
        .await?;
        Ok(Backlog {
            issues,
            epics,
            sprints,
        })
    }

    pub async fn roadmap(&self, user: i64, project: i64) -> Result<Vec<IssueRow>> {
        self.require(user, project, Role::Viewer).await?;
        Ok(sqlx::query_as(&format!(
            "{ROW_SELECT} JOIN issue_types t ON t.id = i.type_id WHERE i.project_id = $1 AND t.level = 0 ORDER BY COALESCE(i.start_date, i.due_date, '9999'), i.id LIMIT 200"
        ))
        .bind(project)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn epic_progress(&self, user: i64, project: i64) -> Result<Vec<(i64, i64, i64)>> {
        self.require(user, project, Role::Viewer).await?;
        Ok(sqlx::query_as(
            "SELECT c.parent_id, count(*), count(*) FILTER (WHERE s.category = 'done')
             FROM issues c JOIN statuses s ON s.id = c.status_id
             WHERE c.project_id = $1 AND c.parent_id IN (
                 SELECT i.id FROM issues i JOIN issue_types t ON t.id = i.type_id WHERE i.project_id = $1 AND t.level = 0)
             GROUP BY c.parent_id",
        )
        .bind(project)
        .fetch_all(&self.db)
        .await?)
    }
}
