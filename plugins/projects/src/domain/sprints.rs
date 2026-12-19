use serde::Deserialize;

use super::Projects;
use super::model::{Role, Sprint};
use crate::secret::unix_now;
use crate::{Error, Result};

const SELECT: &str = "SELECT id, project_id, name, goal, state, starts_at, ends_at, completed_at, committed_points, completed_points FROM sprints";

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SprintStart {
    pub name: Option<String>,
    pub goal: String,
    pub starts_at: i64,
    pub ends_at: i64,
}

fn clean_name(text: &str) -> Result<&str> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 80 {
        return Err(Error::invalid("name", "use 1 to 80 characters"));
    }
    Ok(text)
}

impl Projects {
    pub async fn create_sprint(
        &self,
        user: i64,
        project: i64,
        name: Option<&str>,
    ) -> Result<Sprint> {
        self.require(user, project, Role::Member).await?;
        let key: String = sqlx::query_scalar("SELECT key FROM projects WHERE id = $1")
            .bind(project)
            .fetch_one(&self.db)
            .await?;
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM sprints WHERE project_id = $1")
            .bind(project)
            .fetch_one(&self.db)
            .await?;
        let name = match name {
            Some(name) => clean_name(name)?.to_owned(),
            None => format!("{key} Sprint {}", count + 1),
        };
        Ok(sqlx::query_as(
            "INSERT INTO sprints (project_id, name, created_at) VALUES ($1, $2, $3)
             RETURNING id, project_id, name, goal, state, starts_at, ends_at, completed_at, committed_points, completed_points",
        )
        .bind(project)
        .bind(name)
        .bind(unix_now())
        .fetch_one(&self.db)
        .await?)
    }

    async fn sprint_project(&self, sprint: i64) -> Result<(i64, String)> {
        sqlx::query_as("SELECT project_id, state FROM sprints WHERE id = $1")
            .bind(sprint)
            .fetch_optional(&self.db)
            .await?
            .ok_or(Error::NotFound)
    }

    pub async fn rename_sprint(
        &self,
        user: i64,
        sprint: i64,
        name: &str,
        goal: &str,
    ) -> Result<Sprint> {
        let (project, _) = self.sprint_project(sprint).await?;
        self.require(user, project, Role::Member).await?;
        Ok(sqlx::query_as(&format!(
            "UPDATE sprints SET name = $2, goal = $3 WHERE id = $1 RETURNING {}",
            &SELECT[7..SELECT.len() - 13]
        ))
        .bind(sprint)
        .bind(clean_name(name)?)
        .bind(goal.chars().take(500).collect::<String>())
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn start_sprint(
        &self,
        user: i64,
        sprint: i64,
        start: &SprintStart,
    ) -> Result<Sprint> {
        let (project, state) = self.sprint_project(sprint).await?;
        self.require(user, project, Role::Admin).await?;
        if state != "planned" {
            return Err(Error::invalid("sprint", "only a planned sprint can start"));
        }
        if start.ends_at <= start.starts_at {
            return Err(Error::invalid("endsAt", "the end must follow the start"));
        }
        let name = start.name.as_deref().map(clean_name).transpose()?;
        let started = sqlx::query_as(
            "UPDATE sprints SET state = 'active', name = COALESCE($2, name), goal = $3, starts_at = $4, ends_at = $5,
                committed_points = (SELECT COALESCE(sum(points), 0) FROM issues WHERE sprint_id = $1)
             WHERE id = $1 RETURNING id, project_id, name, goal, state, starts_at, ends_at, completed_at, committed_points, completed_points",
        )
        .bind(sprint)
        .bind(name)
        .bind(start.goal.chars().take(500).collect::<String>())
        .bind(start.starts_at)
        .bind(start.ends_at)
        .fetch_one(&self.db)
        .await
        .map_err(|error| {
            let error = Error::from(error);
            if error.is_unique_violation() { Error::invalid("sprint", "another sprint is already active") } else { error }
        })?;
        Ok(started)
    }

    pub async fn complete_sprint(
        &self,
        user: i64,
        sprint: i64,
        move_to: Option<i64>,
    ) -> Result<Sprint> {
        let (project, state) = self.sprint_project(sprint).await?;
        self.require(user, project, Role::Admin).await?;
        if state != "active" {
            return Err(Error::invalid(
                "sprint",
                "only an active sprint can be completed",
            ));
        }
        if let Some(target) = move_to {
            self.check_sprint(project, target).await?;
            if target == sprint {
                return Err(Error::invalid("sprint", "choose another sprint"));
            }
        }
        let mut tx = self.db.begin().await?;
        sqlx::query_scalar::<_, i64>("SELECT id FROM projects WHERE id = $1 FOR UPDATE")
            .bind(project)
            .fetch_one(&mut *tx)
            .await?;
        sqlx::query(
            "UPDATE sprints SET completed_points = (SELECT COALESCE(sum(points), 0) FROM issues WHERE sprint_id = $1 AND resolved_at IS NOT NULL) WHERE id = $1",
        )
        .bind(sprint)
        .execute(&mut *tx)
        .await?;
        sqlx::query("UPDATE issues SET sprint_id = $2, updated_at = $3 WHERE sprint_id = $1 AND resolved_at IS NULL")
            .bind(sprint)
            .bind(move_to)
            .bind(unix_now())
            .execute(&mut *tx)
            .await?;
        let done = sqlx::query_as(
            "UPDATE sprints SET state = 'closed', completed_at = $2 WHERE id = $1
             RETURNING id, project_id, name, goal, state, starts_at, ends_at, completed_at, committed_points, completed_points",
        )
        .bind(sprint)
        .bind(unix_now())
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(done)
    }

    pub async fn delete_sprint(&self, user: i64, sprint: i64) -> Result<()> {
        let (project, state) = self.sprint_project(sprint).await?;
        self.require(user, project, Role::Admin).await?;
        if state == "active" {
            return Err(Error::invalid("sprint", "complete the active sprint first"));
        }
        sqlx::query("DELETE FROM sprints WHERE id = $1")
            .bind(sprint)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
