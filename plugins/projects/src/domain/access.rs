use super::Projects;
use super::model::Role;
use crate::iam::{Held, Resource};
use crate::{Error, Result};

impl Projects {
    pub async fn role(&self, user: i64, project: i64) -> Result<Option<Role>> {
        let level: i32 = sqlx::query_scalar("SELECT project_role($1, $2)")
            .bind(user)
            .bind(project)
            .fetch_one(&self.db)
            .await?;
        Ok(Role::from_level(level))
    }

    pub async fn require(&self, user: i64, project: i64, minimum: Role) -> Result<Role> {
        let level: i32 = sqlx::query_scalar("SELECT project_role($1, $2)")
            .bind(user)
            .bind(project)
            .fetch_one(&self.db)
            .await?;
        self.iam
            .require_held(
                user,
                minimum.action(),
                Resource::project(project),
                &Held::project(level),
            )
            .await?;
        Role::from_level(level).ok_or(Error::NotFound)
    }

    pub async fn project_of_key(&self, user: i64, key: &str) -> Result<i64> {
        let found: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM projects WHERE key = upper($1) AND project_role($2, id) > 0",
        )
        .bind(key)
        .bind(user)
        .fetch_optional(&self.db)
        .await?;
        found.ok_or(Error::NotFound)
    }

    pub async fn project_of_issue(&self, issue: i64) -> Result<i64> {
        let found: Option<i64> = sqlx::query_scalar("SELECT project_id FROM issues WHERE id = $1")
            .bind(issue)
            .fetch_optional(&self.db)
            .await?;
        found.ok_or(Error::NotFound)
    }

    pub async fn issue_access(&self, user: i64, issue: i64, minimum: Role) -> Result<(i64, Role)> {
        let project = self.project_of_issue(issue).await?;
        let role = self.require(user, project, minimum).await?;
        Ok((project, role))
    }

    pub async fn issue_by_key(&self, user: i64, key: &str) -> Result<i64> {
        let (project_key, number) = parse_key(key).ok_or(Error::NotFound)?;
        let found: Option<i64> = sqlx::query_scalar(
            "SELECT i.id FROM issues i JOIN projects p ON p.id = i.project_id
             WHERE p.key = $1 AND i.number = $2 AND project_role($3, p.id) > 0",
        )
        .bind(project_key)
        .bind(number)
        .bind(user)
        .fetch_optional(&self.db)
        .await?;
        found.ok_or(Error::NotFound)
    }
}

pub fn parse_key(text: &str) -> Option<(String, i64)> {
    let (project, number) = text.trim().rsplit_once('-')?;
    let number: i64 = number.parse().ok()?;
    if project.is_empty() || number < 1 {
        return None;
    }
    Some((project.to_uppercase(), number))
}
