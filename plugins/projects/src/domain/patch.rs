use std::collections::BTreeMap;

use serde_json::Value;
use sqlx::{Postgres, Transaction};

use super::Projects;
use super::activity;
use super::issue_write::{clean_labels, valid_date};
use super::issues::clean_summary;
use super::model::{IssueDetail, IssuePatch, Role};
use super::rich;
use crate::secret::unix_now;
use crate::{Error, Result};

const FIELDS: &str = "SELECT f.k, f.v FROM issues i
    LEFT JOIN issue_types t ON t.id = i.type_id LEFT JOIN statuses s ON s.id = i.status_id
    LEFT JOIN users a ON a.id = i.assignee_id LEFT JOIN issues par ON par.id = i.parent_id
    LEFT JOIN sprints sp ON sp.id = i.sprint_id,
    LATERAL unnest(
        ARRAY['summary','type','status','resolution','priority','assignee','parent','sprint','labels','startDate','dueDate','points','originalEstimate','remainingEstimate','components','fixVersions','description'],
        ARRAY[i.summary, t.name, s.name, i.resolution, i.priority::text, a.display_name, par.summary, sp.name, array_to_string(i.labels, ', '),
              i.start_date, i.due_date, i.points::text, i.original_estimate::text, i.remaining_estimate::text,
              (SELECT string_agg(c.name, ', ' ORDER BY c.name) FROM issue_components ic JOIN components c ON c.id = ic.component_id WHERE ic.issue_id = i.id),
              (SELECT string_agg(v.name, ', ' ORDER BY v.name) FROM issue_versions iv JOIN fix_versions v ON v.id = iv.version_id WHERE iv.issue_id = i.id),
              CASE WHEN i.description_text = '' THEN NULL ELSE md5(i.description_text) END]
    ) AS f(k, v) WHERE i.id = $1";

pub(super) async fn snapshot(
    tx: &mut Transaction<'_, Postgres>,
    id: i64,
) -> Result<BTreeMap<String, Option<String>>> {
    let rows: Vec<(String, Option<String>)> =
        sqlx::query_as(FIELDS).bind(id).fetch_all(&mut **tx).await?;
    Ok(rows.into_iter().collect())
}

pub(super) async fn diff_and_log(
    tx: &mut Transaction<'_, Postgres>,
    id: i64,
    actor: i64,
    before: &BTreeMap<String, Option<String>>,
) -> Result<()> {
    let after = snapshot(tx, id).await?;
    for (field, new) in &after {
        let old = before.get(field).cloned().flatten();
        if old == *new {
            continue;
        }
        if field == "description" {
            activity::log(tx, id, actor, field, None, None).await?;
        } else {
            activity::log(tx, id, actor, field, old.as_deref(), new.as_deref()).await?;
        }
    }
    Ok(())
}

fn check_estimate(value: Option<Option<i32>>, field: &'static str) -> Result<()> {
    if value
        .flatten()
        .is_some_and(|v| !(0..=10_000_000).contains(&v))
    {
        return Err(Error::invalid(field, "use minutes from 0"));
    }
    Ok(())
}

fn description_of(patch: &IssuePatch) -> Result<Option<(Option<String>, String)>> {
    Ok(match &patch.description {
        Some(Some(doc)) => Some((Some(doc.to_string()), rich::plain_text(doc)?)),
        Some(None) => Some((None, String::new())),
        None => None,
    })
}

async fn notify_patch(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    id: i64,
    user: i64,
    patch: &IssuePatch,
    old_assignee: Option<i64>,
) -> Result<()> {
    let new_assignee = patch.assignee_id.flatten();
    match new_assignee {
        Some(assignee) if patch.assignee_id.is_some() && new_assignee != old_assignee => {
            sqlx::query("INSERT INTO issue_watchers (issue_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
                .bind(id)
                .bind(assignee)
                .execute(&mut **tx)
                .await?;
            activity::notify(tx, id, user, "assigned", &[assignee]).await?;
        }
        _ if patch.assignee_id.is_some() && new_assignee != old_assignee => {}
        _ => {
            let watchers = activity::watcher_ids(tx, id).await?;
            activity::notify(tx, id, user, "changed", &watchers).await?;
        }
    }
    Ok(())
}

impl Projects {
    pub async fn update_issue(
        &self,
        user: i64,
        id: i64,
        patch: &IssuePatch,
    ) -> Result<IssueDetail> {
        let (project, _) = self.issue_access(user, id, Role::Member).await?;
        self.validate_patch(project, id, patch).await?;
        let mut tx = self.db.begin().await?;
        self.lock_issue(&mut tx, id).await?;
        let before = snapshot(&mut tx, id).await?;
        let old_assignee: Option<i64> =
            sqlx::query_scalar("SELECT assignee_id FROM issues WHERE id = $1")
                .bind(id)
                .fetch_one(&mut *tx)
                .await?;
        let description = description_of(patch)?;
        sqlx::query(
            "UPDATE issues SET
                summary = COALESCE($2, summary), type_id = COALESCE($3, type_id), priority = COALESCE($4, priority),
                assignee_id = CASE WHEN $5 THEN $6 ELSE assignee_id END,
                parent_id = CASE WHEN $7 THEN $8 ELSE parent_id END,
                labels = COALESCE($9, labels),
                start_date = CASE WHEN $10 THEN $11 ELSE start_date END,
                due_date = CASE WHEN $12 THEN $13 ELSE due_date END,
                points = CASE WHEN $14 THEN $15 ELSE points END,
                original_estimate = CASE WHEN $16 THEN $17 ELSE original_estimate END,
                remaining_estimate = CASE WHEN $18 THEN $19 ELSE remaining_estimate END,
                description = CASE WHEN $20 THEN $21::jsonb ELSE description END,
                description_text = CASE WHEN $20 THEN $22 ELSE description_text END,
                updated_at = $23
             WHERE id = $1",
        )
        .bind(id)
        .bind(patch.summary.as_deref().map(clean_summary).transpose()?)
        .bind(patch.type_id)
        .bind(patch.priority)
        .bind(patch.assignee_id.is_some())
        .bind(patch.assignee_id.flatten())
        .bind(patch.parent_id.is_some())
        .bind(patch.parent_id.flatten())
        .bind(patch.labels.as_deref().map(clean_labels).transpose()?)
        .bind(patch.start_date.is_some())
        .bind(patch.start_date.clone().flatten())
        .bind(patch.due_date.is_some())
        .bind(patch.due_date.clone().flatten())
        .bind(patch.points.is_some())
        .bind(patch.points.flatten())
        .bind(patch.original_estimate.is_some())
        .bind(patch.original_estimate.flatten())
        .bind(patch.remaining_estimate.is_some())
        .bind(patch.remaining_estimate.flatten())
        .bind(description.is_some())
        .bind(description.as_ref().and_then(|d| d.0.clone()))
        .bind(description.as_ref().map(|d| d.1.clone()).unwrap_or_default())
        .bind(unix_now())
        .execute(&mut *tx)
        .await?;
        self.replace_sets(&mut tx, id, patch).await?;
        self.apply_values(&mut tx, id, project, patch).await?;
        diff_and_log(&mut tx, id, user, &before).await?;
        notify_patch(&mut tx, id, user, patch, old_assignee).await?;
        tx.commit().await?;
        self.issue(user, id).await
    }

    async fn validate_patch(&self, project: i64, id: i64, patch: &IssuePatch) -> Result<()> {
        if patch.priority.is_some_and(|p| !(1..=5).contains(&p)) {
            return Err(Error::invalid("priority", "use 1 to 5"));
        }
        for date in [&patch.start_date, &patch.due_date]
            .into_iter()
            .flatten()
            .flatten()
        {
            if !valid_date(date) {
                return Err(Error::invalid("dueDate", "use YYYY-MM-DD"));
            }
        }
        if patch
            .points
            .flatten()
            .is_some_and(|p| !(0.0..=10_000.0).contains(&p))
        {
            return Err(Error::invalid("points", "use a number from 0"));
        }
        check_estimate(patch.original_estimate, "originalEstimate")?;
        check_estimate(patch.remaining_estimate, "remainingEstimate")?;
        if let Some(Some(assignee)) = patch.assignee_id {
            self.check_assignee(project, assignee).await?;
        }
        let own_level: i32 = sqlx::query_scalar(
            "SELECT t.level FROM issues i JOIN issue_types t ON t.id = i.type_id WHERE i.id = $1",
        )
        .bind(id)
        .fetch_one(&self.db)
        .await?;
        let level: i32 = match patch.type_id {
            Some(type_id) => sqlx::query_scalar(
                "SELECT level FROM issue_types WHERE id = $1 AND project_id = $2",
            )
            .bind(type_id)
            .bind(project)
            .fetch_optional(&self.db)
            .await?
            .ok_or_else(|| Error::invalid("type", "unknown type"))?,
            None => own_level,
        };
        if let Some(Some(parent)) = patch.parent_id {
            if parent == id {
                return Err(Error::invalid(
                    "parent",
                    "an issue cannot be its own parent",
                ));
            }
            self.check_parent(project, parent, level).await?;
        }
        Ok(())
    }

    async fn replace_sets(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: i64,
        patch: &IssuePatch,
    ) -> Result<()> {
        if let Some(components) = &patch.component_ids {
            sqlx::query("DELETE FROM issue_components WHERE issue_id = $1")
                .bind(id)
                .execute(&mut **tx)
                .await?;
            self.attach_sets(tx, id, components, &[]).await?;
        }
        if let Some(versions) = &patch.version_ids {
            sqlx::query("DELETE FROM issue_versions WHERE issue_id = $1")
                .bind(id)
                .execute(&mut **tx)
                .await?;
            self.attach_sets(tx, id, &[], versions).await?;
        }
        Ok(())
    }

    async fn apply_values(
        &self,
        tx: &mut Transaction<'_, Postgres>,
        id: i64,
        project: i64,
        patch: &IssuePatch,
    ) -> Result<()> {
        let Some(values) = &patch.values else {
            return Ok(());
        };
        for (field, value) in values {
            let field: i64 = field
                .parse()
                .map_err(|_| Error::invalid("values", "unknown field"))?;
            let kind: Option<String> = sqlx::query_scalar(
                "SELECT kind FROM custom_fields WHERE id = $1 AND project_id = $2",
            )
            .bind(field)
            .bind(project)
            .fetch_optional(&mut **tx)
            .await?;
            let kind = kind.ok_or_else(|| Error::invalid("values", "unknown field"))?;
            match value {
                None | Some(Value::Null) => {
                    sqlx::query("DELETE FROM issue_values WHERE issue_id = $1 AND field_id = $2")
                        .bind(id)
                        .bind(field)
                        .execute(&mut **tx)
                        .await?;
                }
                Some(value) => {
                    let valid = match kind.as_str() {
                        "number" | "user" => value.is_number(),
                        "text" | "date" | "select" => {
                            value.as_str().is_some_and(|s| s.len() <= 2000)
                        }
                        _ => value
                            .as_array()
                            .is_some_and(|a| a.len() <= 50 && a.iter().all(Value::is_string)),
                    };
                    if !valid {
                        return Err(Error::invalid("values", "the value does not fit the field"));
                    }
                    sqlx::query(
                        "INSERT INTO issue_values (issue_id, field_id, value) VALUES ($1, $2, $3::jsonb)
                         ON CONFLICT (issue_id, field_id) DO UPDATE SET value = EXCLUDED.value",
                    )
                    .bind(id)
                    .bind(field)
                    .bind(value.to_string())
                    .execute(&mut **tx)
                    .await?;
                }
            }
        }
        Ok(())
    }
}
