use super::Projects;
use super::configure::ConfigChange;
use crate::{Error, Result};

fn name_of(text: &str) -> Result<&str> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 60 {
        return Err(Error::invalid("name", "use 1 to 60 characters"));
    }
    Ok(text)
}

impl Projects {
    pub(super) async fn apply_catalogue(&self, project: i64, change: &ConfigChange) -> Result<()> {
        match change {
            ConfigChange::AddType {
                name,
                icon,
                color,
                level,
            } => {
                if !(0..=2).contains(level) {
                    return Err(Error::invalid("level", "use 0, 1 or 2"));
                }
                sqlx::query(
                    "INSERT INTO issue_types (project_id, name, icon, color, level, position)
                     VALUES ($1, $2, $3, $4, $5, COALESCE((SELECT max(position) + 1 FROM issue_types WHERE project_id = $1), 0))",
                )
                .bind(project)
                .bind(name_of(name)?)
                .bind(icon.chars().take(40).collect::<String>())
                .bind(color.chars().take(7).collect::<String>())
                .bind(level)
                .execute(&self.db)
                .await?;
            }
            ConfigChange::DeleteType { id } => {
                let used: i64 =
                    sqlx::query_scalar("SELECT count(*) FROM issues WHERE type_id = $1")
                        .bind(id)
                        .fetch_one(&self.db)
                        .await?;
                if used > 0 {
                    return Err(Error::invalid("type", "issues still use this type"));
                }
                sqlx::query("DELETE FROM issue_types WHERE id = $1 AND project_id = $2")
                    .bind(id)
                    .bind(project)
                    .execute(&self.db)
                    .await?;
            }
            ConfigChange::AddComponent { name } => {
                sqlx::query("INSERT INTO components (project_id, name) VALUES ($1, $2)")
                    .bind(project)
                    .bind(name_of(name)?)
                    .execute(&self.db)
                    .await?;
            }
            ConfigChange::DeleteComponent { id } => {
                sqlx::query("DELETE FROM components WHERE id = $1 AND project_id = $2")
                    .bind(id)
                    .bind(project)
                    .execute(&self.db)
                    .await?;
            }
            other => self.apply_releases(project, other).await?,
        }
        Ok(())
    }

    async fn apply_version(&self, project: i64, change: &ConfigChange) -> Result<()> {
        match change {
            ConfigChange::AddVersion { name, release_date } => {
                self.add_version(project, name, release_date.as_deref())
                    .await?;
            }
            ConfigChange::ReleaseVersion { id, released } => {
                sqlx::query(
                    "UPDATE fix_versions SET released = $3 WHERE id = $1 AND project_id = $2",
                )
                .bind(id)
                .bind(project)
                .bind(released)
                .execute(&self.db)
                .await?;
            }
            ConfigChange::UpdateVersion {
                id,
                name,
                start_date,
                release_date,
                description,
            } => {
                self.update_version(
                    project,
                    *id,
                    name,
                    start_date.as_deref(),
                    release_date.as_deref(),
                    description,
                )
                .await?;
            }
            ConfigChange::ArchiveVersion { id, archived } => {
                sqlx::query(
                    "UPDATE fix_versions SET archived = $3 WHERE id = $1 AND project_id = $2",
                )
                .bind(id)
                .bind(project)
                .bind(archived)
                .execute(&self.db)
                .await?;
            }
            ConfigChange::DeleteVersion { id } => {
                sqlx::query("DELETE FROM fix_versions WHERE id = $1 AND project_id = $2")
                    .bind(id)
                    .bind(project)
                    .execute(&self.db)
                    .await?;
            }
            _ => {}
        }
        Ok(())
    }

    async fn apply_releases(&self, project: i64, change: &ConfigChange) -> Result<()> {
        match change {
            ConfigChange::AddVersion { .. }
            | ConfigChange::ReleaseVersion { .. }
            | ConfigChange::UpdateVersion { .. }
            | ConfigChange::ArchiveVersion { .. }
            | ConfigChange::DeleteVersion { .. } => self.apply_version(project, change).await?,
            ConfigChange::AddField {
                name,
                kind,
                options,
            } => self.add_field(project, name, kind, options).await?,
            ConfigChange::DeleteField { id } => {
                sqlx::query("DELETE FROM custom_fields WHERE id = $1 AND project_id = $2")
                    .bind(id)
                    .bind(project)
                    .execute(&self.db)
                    .await?;
            }
            _ => {}
        }
        Ok(())
    }

    async fn add_version(
        &self,
        project: i64,
        name: &str,
        release_date: Option<&str>,
    ) -> Result<()> {
        if release_date.is_some_and(|d| !super::issue_write::valid_date(d)) {
            return Err(Error::invalid("releaseDate", "use YYYY-MM-DD"));
        }
        sqlx::query(
            "INSERT INTO fix_versions (project_id, name, release_date) VALUES ($1, $2, $3)",
        )
        .bind(project)
        .bind(name_of(name)?)
        .bind(release_date)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    async fn update_version(
        &self,
        project: i64,
        id: i64,
        name: &str,
        start_date: Option<&str>,
        release_date: Option<&str>,
        description: &str,
    ) -> Result<()> {
        for (field, date) in [("startDate", start_date), ("releaseDate", release_date)] {
            if date.is_some_and(|d| !super::issue_write::valid_date(d)) {
                return Err(Error::invalid(field, "use YYYY-MM-DD"));
            }
        }
        if description.chars().count() > 2000 {
            return Err(Error::invalid("description", "up to 2000 characters"));
        }
        let done = sqlx::query(
            "UPDATE fix_versions SET name = $3, start_date = $4, release_date = $5, description = $6 WHERE id = $1 AND project_id = $2",
        )
        .bind(id)
        .bind(project)
        .bind(name_of(name)?)
        .bind(start_date)
        .bind(release_date)
        .bind(description)
        .execute(&self.db)
        .await?;
        if done.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    async fn add_field(
        &self,
        project: i64,
        name: &str,
        kind: &str,
        options: &[String],
    ) -> Result<()> {
        if !matches!(
            kind,
            "text" | "number" | "date" | "select" | "multiselect" | "user"
        ) {
            return Err(Error::invalid("kind", "unknown field kind"));
        }
        let options: Vec<&str> = options.iter().map(String::as_str).take(50).collect();
        sqlx::query("INSERT INTO custom_fields (project_id, name, kind, options) VALUES ($1, $2, $3, $4::jsonb)")
            .bind(project)
            .bind(name_of(name)?)
            .bind(kind)
            .bind(serde_json::to_string(&options).unwrap_or_else(|_| "[]".to_owned()))
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
