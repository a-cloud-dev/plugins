use serde::Deserialize;
use serde_json::Value;

use super::Projects;
use super::model::{
    Column, Component, Config, CustomField, FixVersion, IssueType, Role, Sprint, Status, Transition,
};
use crate::{Error, Result};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ColumnInput {
    pub name: String,
    pub wip_limit: Option<i32>,
    pub status_ids: Vec<i64>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(
    tag = "action",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum ConfigChange {
    AddStatus {
        name: String,
        category: String,
    },
    RenameStatus {
        id: i64,
        name: String,
        category: String,
    },
    DeleteStatus {
        id: i64,
    },
    AddTransition {
        name: String,
        from_status_id: Option<i64>,
        to_status_id: i64,
    },
    RemoveTransition {
        id: i64,
    },
    SetColumns {
        columns: Vec<ColumnInput>,
    },
    AddType {
        name: String,
        icon: String,
        color: String,
        level: i32,
    },
    DeleteType {
        id: i64,
    },
    AddComponent {
        name: String,
    },
    DeleteComponent {
        id: i64,
    },
    AddVersion {
        name: String,
        release_date: Option<String>,
    },
    ReleaseVersion {
        id: i64,
        released: bool,
    },
    DeleteVersion {
        id: i64,
    },
    UpdateVersion {
        id: i64,
        name: String,
        start_date: Option<String>,
        release_date: Option<String>,
        description: String,
    },
    ArchiveVersion {
        id: i64,
        archived: bool,
    },
    AddField {
        name: String,
        kind: String,
        options: Vec<String>,
    },
    DeleteField {
        id: i64,
    },
}

fn name_of(text: &str) -> Result<&str> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 60 {
        return Err(Error::invalid("name", "use 1 to 60 characters"));
    }
    Ok(text)
}

fn category_of(text: &str) -> Result<&str> {
    match text {
        "todo" | "progress" | "done" => Ok(text),
        _ => Err(Error::invalid("category", "use todo, progress or done")),
    }
}

type ColumnRow = (i64, String, i32, Option<i32>, Vec<i64>);

impl Projects {
    async fn query_all<T>(&self, sql: &str, project: i64) -> Result<Vec<T>>
    where
        T: for<'r> sqlx::FromRow<'r, sqlx::postgres::PgRow> + Send + Unpin,
    {
        Ok(sqlx::query_as(sql)
            .bind(project)
            .fetch_all(&self.db)
            .await?)
    }

    pub async fn config(&self, user: i64, project: i64) -> Result<Config> {
        self.require(user, project, Role::Viewer).await?;
        let (types, statuses, transitions, components, versions, sprints, columns, fields, members) =
            tokio::try_join!(
                self.query_all::<IssueType>(
                    "SELECT id, name, icon, color, level FROM issue_types WHERE project_id = $1 ORDER BY position, id",
                    project,
                ),
                self.query_all::<Status>(
                    "SELECT id, name, category, position FROM statuses WHERE project_id = $1 ORDER BY position, id",
                    project,
                ),
                self.query_all::<Transition>(
                    "SELECT id, name, from_status_id, to_status_id FROM transitions WHERE project_id = $1 ORDER BY id",
                    project,
                ),
                self.query_all::<Component>(
                    "SELECT id, name FROM components WHERE project_id = $1 ORDER BY lower(name)",
                    project,
                ),
                self.query_all::<FixVersion>(
                    "SELECT id, name, start_date, release_date, description, released, archived FROM fix_versions WHERE project_id = $1 ORDER BY archived, released, release_date NULLS LAST, id",
                    project,
                ),
                self.query_all::<Sprint>(
                    "SELECT id, project_id, name, goal, state, starts_at, ends_at, completed_at, committed_points, completed_points FROM sprints WHERE project_id = $1 AND state <> 'closed' ORDER BY id",
                    project,
                ),
                self.columns(project),
                self.fields(project),
                self.members(user, project),
            )?;
        Ok(Config {
            types,
            statuses,
            transitions,
            columns,
            components,
            versions,
            fields,
            members,
            sprints,
        })
    }

    async fn fields(&self, project: i64) -> Result<Vec<CustomField>> {
        let rows: Vec<(i64, String, String, sqlx::types::Json<Value>)> = sqlx::query_as(
            "SELECT id, name, kind, options FROM custom_fields WHERE project_id = $1 ORDER BY id",
        )
        .bind(project)
        .fetch_all(&self.db)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(id, name, kind, options)| CustomField {
                id,
                name,
                kind,
                options: options.0,
            })
            .collect())
    }

    pub(crate) async fn columns(&self, project: i64) -> Result<Vec<Column>> {
        let rows: Vec<ColumnRow> = sqlx::query_as(
            "SELECT c.id, c.name, c.position, c.wip_limit,
                    COALESCE(array_agg(cs.status_id ORDER BY s.position) FILTER (WHERE cs.status_id IS NOT NULL), '{}')
             FROM board_columns c LEFT JOIN board_column_statuses cs ON cs.column_id = c.id
             LEFT JOIN statuses s ON s.id = cs.status_id
             WHERE c.project_id = $1 GROUP BY c.id ORDER BY c.position, c.id",
        )
        .bind(project)
        .fetch_all(&self.db)
        .await?;
        Ok(rows
            .into_iter()
            .map(|(id, name, position, wip_limit, status_ids)| Column {
                id,
                name,
                position,
                wip_limit,
                status_ids,
            })
            .collect())
    }

    pub async fn change_config(
        &self,
        user: i64,
        project: i64,
        change: &ConfigChange,
    ) -> Result<Config> {
        self.require(user, project, Role::Admin).await?;
        match change {
            ConfigChange::SetColumns { columns } => self.set_columns(project, columns).await?,
            other => self
                .apply(project, other)
                .await
                .map_err(|e| e.or_exists("name"))?,
        }
        self.config(user, project).await
    }

    async fn apply(&self, project: i64, change: &ConfigChange) -> Result<()> {
        match change {
            ConfigChange::AddStatus { name, category } => {
                sqlx::query(
                    "INSERT INTO statuses (project_id, name, category, position)
                     VALUES ($1, $2, $3, COALESCE((SELECT max(position) + 1 FROM statuses WHERE project_id = $1), 0))",
                )
                .bind(project)
                .bind(name_of(name)?)
                .bind(category_of(category)?)
                .execute(&self.db)
                .await?;
            }
            ConfigChange::RenameStatus { id, name, category } => {
                sqlx::query("UPDATE statuses SET name = $3, category = $4 WHERE id = $1 AND project_id = $2")
                    .bind(id)
                    .bind(project)
                    .bind(name_of(name)?)
                    .bind(category_of(category)?)
                    .execute(&self.db)
                    .await?;
            }
            ConfigChange::DeleteStatus { id } => self.delete_status(project, *id).await?,
            ConfigChange::AddTransition {
                name,
                from_status_id,
                to_status_id,
            } => {
                sqlx::query(
                    "INSERT INTO transitions (project_id, name, from_status_id, to_status_id)
                     SELECT $1, $2, $3, $4 WHERE EXISTS (SELECT 1 FROM statuses WHERE id = $4 AND project_id = $1)",
                )
                .bind(project)
                .bind(name_of(name)?)
                .bind(from_status_id)
                .bind(to_status_id)
                .execute(&self.db)
                .await?;
            }
            ConfigChange::RemoveTransition { id } => {
                sqlx::query("DELETE FROM transitions WHERE id = $1 AND project_id = $2")
                    .bind(id)
                    .bind(project)
                    .execute(&self.db)
                    .await?;
            }
            other => self.apply_catalogue(project, other).await?,
        }
        Ok(())
    }

    async fn delete_status(&self, project: i64, id: i64) -> Result<()> {
        let used: i64 = sqlx::query_scalar("SELECT count(*) FROM issues WHERE status_id = $1")
            .bind(id)
            .fetch_one(&self.db)
            .await?;
        if used > 0 {
            return Err(Error::invalid("status", "issues still use this status"));
        }
        let left: i64 =
            sqlx::query_scalar("SELECT count(*) FROM statuses WHERE project_id = $1 AND id <> $2")
                .bind(project)
                .bind(id)
                .fetch_one(&self.db)
                .await?;
        if left == 0 {
            return Err(Error::invalid("status", "a project needs a status"));
        }
        sqlx::query("DELETE FROM statuses WHERE id = $1 AND project_id = $2")
            .bind(id)
            .bind(project)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    async fn set_columns(&self, project: i64, columns: &[ColumnInput]) -> Result<()> {
        if columns.is_empty() || columns.len() > 20 {
            return Err(Error::invalid("columns", "use 1 to 20 columns"));
        }
        let mut tx = self.db.begin().await?;
        sqlx::query("DELETE FROM board_columns WHERE project_id = $1")
            .bind(project)
            .execute(&mut *tx)
            .await?;
        for (position, column) in columns.iter().enumerate() {
            let id: i64 = sqlx::query_scalar(
                "INSERT INTO board_columns (project_id, name, position, wip_limit) VALUES ($1, $2, $3, $4) RETURNING id",
            )
            .bind(project)
            .bind(name_of(&column.name)?)
            .bind(i32::try_from(position).unwrap_or(0))
            .bind(column.wip_limit.filter(|limit| *limit > 0))
            .fetch_one(&mut *tx)
            .await?;
            sqlx::query(
                "INSERT INTO board_column_statuses (status_id, column_id)
                 SELECT id, $1 FROM statuses WHERE project_id = $2 AND id = ANY($3)",
            )
            .bind(id)
            .bind(project)
            .bind(&column.status_ids)
            .execute(&mut *tx)
            .await?;
        }
        let unmapped: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM statuses s WHERE s.project_id = $1 AND NOT EXISTS (SELECT 1 FROM board_column_statuses WHERE status_id = s.id)",
        )
        .bind(project)
        .fetch_one(&mut *tx)
        .await?;
        if unmapped > 0 {
            return Err(Error::invalid("columns", "every status needs a column"));
        }
        tx.commit().await?;
        Ok(())
    }
}
