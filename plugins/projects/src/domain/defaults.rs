use sqlx::{Postgres, Transaction};

use crate::Result;

const TYPES: &[(&str, &str, &str, i32)] = &[
    ("Epic", "bolt", "#9334e6", 0),
    ("Story", "bookmark", "#188038", 1),
    ("Task", "task_alt", "#1a73e8", 1),
    ("Bug", "bug_report", "#d93025", 1),
    ("Subtask", "subdirectory_arrow_right", "#5f6368", 2),
];

const STATUSES: &[(&str, &str)] = &[
    ("To Do", "todo"),
    ("In Progress", "progress"),
    ("In Review", "progress"),
    ("Done", "done"),
];

pub async fn seed(tx: &mut Transaction<'_, Postgres>, project: i64) -> Result<()> {
    for (position, (name, icon, color, level)) in TYPES.iter().enumerate() {
        sqlx::query(
            "INSERT INTO issue_types (project_id, name, icon, color, level, position) VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(project)
        .bind(name)
        .bind(icon)
        .bind(color)
        .bind(level)
        .bind(i32::try_from(position).unwrap_or(0))
        .execute(&mut **tx)
        .await?;
    }
    let mut ids = Vec::new();
    for (position, (name, category)) in STATUSES.iter().enumerate() {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO statuses (project_id, name, category, position) VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(project)
        .bind(name)
        .bind(category)
        .bind(i32::try_from(position).unwrap_or(0))
        .fetch_one(&mut **tx)
        .await?;
        ids.push((id, *name));
    }
    for (id, name) in &ids {
        sqlx::query(
            "INSERT INTO transitions (project_id, name, from_status_id, to_status_id) VALUES ($1, $2, NULL, $3)",
        )
        .bind(project)
        .bind(name)
        .bind(id)
        .execute(&mut **tx)
        .await?;
    }
    for (position, (id, name)) in ids.iter().enumerate() {
        let column: i64 = sqlx::query_scalar(
            "INSERT INTO board_columns (project_id, name, position) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(project)
        .bind(name)
        .bind(i32::try_from(position).unwrap_or(0))
        .fetch_one(&mut **tx)
        .await?;
        sqlx::query("INSERT INTO board_column_statuses (status_id, column_id) VALUES ($1, $2)")
            .bind(id)
            .bind(column)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}
