use serde::Deserialize;

use super::Projects;
use super::defaults;
use super::model::{Member, Project, Role};
use crate::secret::unix_now;
use crate::{Error, Result};

const PROJECT_SELECT: &str = "SELECT p.id, p.key, p.name, p.description, p.lead_id, l.display_name AS lead_name, p.color, p.kind, p.created_at,
    p.archived_at IS NOT NULL AS archived,
    EXISTS (SELECT 1 FROM project_stars s WHERE s.project_id = p.id AND s.user_id = $1) AS starred,
    project_role($1, p.id) AS role,
    (SELECT count(*) FROM issues i JOIN statuses st ON st.id = i.status_id WHERE i.project_id = p.id AND st.category <> 'done') AS open_issues
    FROM projects p LEFT JOIN users l ON l.id = p.lead_id";

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewProject {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub color: Option<String>,
    pub lead_id: Option<i64>,
    pub description: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectPatch {
    pub name: Option<String>,
    pub description: Option<String>,
    pub color: Option<String>,
    pub lead_id: Option<i64>,
    pub archived: Option<bool>,
}

fn valid_color(color: &str) -> bool {
    color.len() == 7 && color.starts_with('#') && color[1..].chars().all(|c| c.is_ascii_hexdigit())
}

fn validated(input: &NewProject) -> Result<(String, String, String)> {
    let key = input.key.trim().to_uppercase();
    let valid_key = key.len() >= 2
        && key.len() <= 10
        && key.chars().next().is_some_and(|c| c.is_ascii_uppercase())
        && key
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    if !valid_key {
        return Err(Error::invalid(
            "key",
            "use 2 to 10 letters or digits, starting with a letter",
        ));
    }
    let name = input.name.trim().to_owned();
    if name.is_empty() || name.chars().count() > 80 {
        return Err(Error::invalid("name", "use 1 to 80 characters"));
    }
    if !matches!(input.kind.as_str(), "scrum" | "kanban") {
        return Err(Error::invalid("kind", "use scrum or kanban"));
    }
    let color = input.color.clone().unwrap_or_else(|| "#1a73e8".to_owned());
    if !valid_color(&color) {
        return Err(Error::invalid("color", "use #rrggbb"));
    }
    Ok((key, name, color))
}

impl Projects {
    pub async fn create(&self, user: i64, input: &NewProject) -> Result<Project> {
        let (key, name, color) = validated(input)?;
        let lead = input.lead_id.unwrap_or(user);
        let mut tx = self.db.begin().await?;
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO projects (key, name, description, lead_id, color, kind, created_by, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id",
        )
        .bind(&key)
        .bind(&name)
        .bind(input.description.clone().unwrap_or_default())
        .bind(lead)
        .bind(&color)
        .bind(&input.kind)
        .bind(user)
        .bind(unix_now())
        .fetch_one(&mut *tx)
        .await
        .map_err(|error| Error::from(error).or_exists(&key))?;
        sqlx::query(
            "INSERT INTO project_members (project_id, user_id, role) VALUES ($1, $2, 'admin')",
        )
        .bind(id)
        .bind(user)
        .execute(&mut *tx)
        .await?;
        if lead != user {
            sqlx::query(
                "INSERT INTO project_members (project_id, user_id, role) SELECT $1, id, 'admin' FROM users WHERE id = $2",
            )
            .bind(id)
            .bind(lead)
            .execute(&mut *tx)
            .await?;
        }
        defaults::seed(&mut tx, id).await?;
        tx.commit().await?;
        self.project(user, id).await
    }

    pub async fn project(&self, user: i64, id: i64) -> Result<Project> {
        self.require(user, id, Role::Viewer).await?;
        Ok(sqlx::query_as(&format!("{PROJECT_SELECT} WHERE p.id = $2"))
            .bind(user)
            .bind(id)
            .fetch_one(&self.db)
            .await?)
    }

    pub async fn directory(&self, user: i64, query: &str, archived: bool) -> Result<Vec<Project>> {
        Ok(sqlx::query_as(&format!(
            "{PROJECT_SELECT} WHERE p.id IN (SELECT visible_projects($1))
             AND (p.archived_at IS NOT NULL) = $3 AND (p.name ILIKE '%' || $2 || '%' OR p.key ILIKE $2 || '%')
             ORDER BY lower(p.name) LIMIT 500"
        ))
        .bind(user)
        .bind(query.replace(['%', '_', '\\'], ""))
        .bind(archived)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn update_project(
        &self,
        user: i64,
        id: i64,
        patch: &ProjectPatch,
    ) -> Result<Project> {
        self.require(user, id, Role::Admin).await?;
        if let Some(color) = &patch.color
            && !valid_color(color)
        {
            return Err(Error::invalid("color", "use #rrggbb"));
        }
        if patch
            .name
            .as_deref()
            .is_some_and(|n| n.trim().is_empty() || n.chars().count() > 80)
        {
            return Err(Error::invalid("name", "use 1 to 80 characters"));
        }
        sqlx::query(
            "UPDATE projects SET name = COALESCE($2, name), description = COALESCE($3, description),
             color = COALESCE($4, color), lead_id = COALESCE($5, lead_id),
             archived_at = CASE WHEN $6::boolean IS NULL THEN archived_at WHEN $6 THEN COALESCE(archived_at, $7) ELSE NULL END
             WHERE id = $1",
        )
        .bind(id)
        .bind(patch.name.as_deref().map(str::trim))
        .bind(patch.description.as_deref())
        .bind(patch.color.as_deref())
        .bind(patch.lead_id)
        .bind(patch.archived)
        .bind(unix_now())
        .execute(&self.db)
        .await?;
        self.project(user, id).await
    }

    pub async fn star(&self, user: i64, id: i64, starred: bool) -> Result<()> {
        self.require(user, id, Role::Viewer).await?;
        if starred {
            sqlx::query("INSERT INTO project_stars (user_id, project_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
        } else {
            sqlx::query("DELETE FROM project_stars WHERE user_id = $1 AND project_id = $2")
        }
        .bind(user)
        .bind(id)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn members(&self, user: i64, id: i64) -> Result<Vec<Member>> {
        self.require(user, id, Role::Viewer).await?;
        Ok(sqlx::query_as(
            "SELECT m.id, m.user_id, m.group_id, COALESCE(u.display_name, g.name) AS name, m.role
             FROM project_members m LEFT JOIN users u ON u.id = m.user_id LEFT JOIN groups g ON g.id = m.group_id
             WHERE m.project_id = $1 ORDER BY (m.group_id IS NOT NULL), lower(COALESCE(u.display_name, g.name))",
        )
        .bind(id)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn set_member(
        &self,
        user: i64,
        id: i64,
        user_id: Option<i64>,
        group_id: Option<i64>,
        role: Role,
    ) -> Result<()> {
        self.require(user, id, Role::Admin).await?;
        if user_id.is_some() == group_id.is_some() {
            return Err(Error::invalid("member", "name a user or a group"));
        }
        let mut tx = self.db.begin().await?;
        sqlx::query("SELECT id FROM projects WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM project_members WHERE project_id = $1 AND user_id IS NOT DISTINCT FROM $2 AND group_id IS NOT DISTINCT FROM $3")
            .bind(id)
            .bind(user_id)
            .bind(group_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "INSERT INTO project_members (project_id, user_id, group_id, role)
             SELECT $1, $2, $3, $4 WHERE EXISTS (SELECT 1 FROM users WHERE id = $2) OR EXISTS (SELECT 1 FROM groups WHERE id = $3)",
        )
        .bind(id)
        .bind(user_id)
        .bind(group_id)
        .bind(role.name())
        .execute(&mut *tx)
        .await?;
        self.ensure_admin_left(&mut tx, id).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn remove_member(&self, user: i64, id: i64, member: i64) -> Result<()> {
        self.require(user, id, Role::Admin).await?;
        let mut tx = self.db.begin().await?;
        sqlx::query("SELECT id FROM projects WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
        sqlx::query("DELETE FROM project_members WHERE id = $1 AND project_id = $2")
            .bind(member)
            .bind(id)
            .execute(&mut *tx)
            .await?;
        self.ensure_admin_left(&mut tx, id).await?;
        tx.commit().await?;
        Ok(())
    }

    async fn ensure_admin_left(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        id: i64,
    ) -> Result<()> {
        let admins: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM project_members WHERE project_id = $1 AND role = 'admin'",
        )
        .bind(id)
        .fetch_one(&mut **tx)
        .await?;
        if admins == 0 {
            return Err(Error::invalid("role", "a project needs one administrator"));
        }
        Ok(())
    }
}
