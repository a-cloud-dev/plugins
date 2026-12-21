use std::collections::BTreeMap;

use serde_json::Value;

use super::Projects;
use super::model::{
    ActivityView, AttachmentView, Comment, CommentView, IssueDetail, IssueRow, LinkView, PersonRef,
    Role, Transition,
};
use crate::iam::{Held, Resource};
use crate::{Error, Result};

pub(crate) const ROW_SELECT: &str = "SELECT i.id, p.key || '-' || i.number AS key, i.project_id, p.key AS project_key, i.number, i.summary,
    i.type_id, i.status_id, i.priority, i.assignee_id, a.display_name AS assignee_name, i.reporter_id,
    i.start_date, i.due_date, i.points, i.parent_id, p.key || '-' || par.number AS parent_key, par.summary AS parent_summary, i.sprint_id, i.rank, i.labels,
    i.resolved_at IS NOT NULL AS resolved, i.created_at, i.updated_at
    FROM issues i JOIN projects p ON p.id = i.project_id
    LEFT JOIN users a ON a.id = i.assignee_id LEFT JOIN issues par ON par.id = i.parent_id";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssueSummary {
    pub key: String,
    pub summary: String,
    pub resolved: bool,
}

impl Projects {
    pub async fn issue_summary(&self, user: i64, key: &str) -> Result<IssueSummary> {
        let (project_key, number) = super::parse_key(key).ok_or(Error::NotFound)?;
        let (project, level): (i64, i32) = sqlx::query_as(
            "SELECT p.id, project_role($2, p.id)
             FROM projects p WHERE p.key = $1 AND project_role($2, p.id) > 0
               AND EXISTS (SELECT 1 FROM issues i WHERE i.project_id = p.id AND i.number = $3)",
        )
        .bind(&project_key)
        .bind(user)
        .bind(number)
        .fetch_one(&self.db)
        .await?;
        self.iam
            .require_held(
                user,
                Role::Viewer.action(),
                Resource::project(project),
                &Held::project(level),
            )
            .await?;
        // Recheck membership in the same statement that reads issue data. An
        // earlier authorization decision cannot substitute for current visibility.
        let (key, summary, resolved): (String, String, bool) = sqlx::query_as(
            "SELECT p.key || '-' || i.number, i.summary, i.resolved_at IS NOT NULL
             FROM issues i JOIN projects p ON p.id = i.project_id
             WHERE p.id = $1 AND p.key = $2 AND i.number = $3
               AND project_role($4, p.id) > 0",
        )
        .bind(project)
        .bind(project_key)
        .bind(number)
        .bind(user)
        .fetch_one(&self.db)
        .await?;
        Ok(IssueSummary {
            key,
            summary,
            resolved,
        })
    }

    pub(crate) async fn row(&self, id: i64) -> Result<IssueRow> {
        Ok(sqlx::query_as(&format!("{ROW_SELECT} WHERE i.id = $1"))
            .bind(id)
            .fetch_one(&self.db)
            .await?)
    }

    async fn issue_meta(
        &self,
        id: i64,
    ) -> Result<(
        Option<sqlx::types::Json<Value>>,
        Option<String>,
        Option<i32>,
        Option<i32>,
    )> {
        Ok(sqlx::query_as(
            "SELECT description, resolution, original_estimate, remaining_estimate FROM issues WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn issue(&self, user: i64, id: i64) -> Result<IssueDetail> {
        let (project, role) = self.issue_access(user, id, Role::Viewer).await?;
        let (
            issue,
            (description, resolution, original, remaining),
            watchers,
            subtasks,
            reporter_name,
            (worklogs, time_spent),
            (component_ids, version_ids),
            values,
            links,
            attachments,
            mut comments,
            activity,
        ) = tokio::try_join!(
            self.row(id),
            self.issue_meta(id),
            self.watchers(id),
            self.subtasks_of(id),
            self.reporter_name(id),
            self.worklog_summary(id),
            self.component_and_version_ids(id),
            self.values(id),
            self.link_views(user, id),
            self.attachment_views(user, id),
            self.comments(id),
            self.activity(id),
        )?;
        let transitions = self.transitions_from(project, issue.status_id).await?;
        comments.truncate(500);
        Ok(IssueDetail {
            watching: watchers.iter().any(|w| w.id == user),
            watchers,
            issue,
            description: description.map(|d| d.0),
            resolution,
            original_estimate: original,
            remaining_estimate: remaining,
            time_spent,
            worklogs,
            component_ids,
            version_ids,
            values,
            links,
            attachments,
            subtasks,
            comments,
            activity,
            transitions,
            may_edit: role >= Role::Member,
            reporter_name,
        })
    }

    async fn component_and_version_ids(&self, id: i64) -> Result<(Vec<i64>, Vec<i64>)> {
        tokio::try_join!(
            self.ids(
                "SELECT component_id FROM issue_components WHERE issue_id = $1",
                id,
            ),
            self.ids(
                "SELECT version_id FROM issue_versions WHERE issue_id = $1",
                id,
            ),
        )
    }

    async fn subtasks_of(&self, id: i64) -> Result<Vec<IssueRow>> {
        Ok(sqlx::query_as(&format!(
            "{ROW_SELECT} WHERE i.parent_id = $1 ORDER BY i.rank, i.id"
        ))
        .bind(id)
        .fetch_all(&self.db)
        .await?)
    }

    async fn reporter_name(&self, id: i64) -> Result<Option<String>> {
        Ok(sqlx::query_scalar(
            "SELECT u.display_name FROM issues i JOIN users u ON u.id = i.reporter_id WHERE i.id = $1",
        )
        .bind(id)
        .fetch_optional(&self.db)
        .await?)
    }

    async fn transitions_from(&self, project: i64, status: i64) -> Result<Vec<Transition>> {
        Ok(sqlx::query_as::<_, Transition>(
            "SELECT t.id, t.name, t.from_status_id, t.to_status_id FROM transitions t
             WHERE t.project_id = $1 AND (t.from_status_id IS NULL OR t.from_status_id = $2) AND t.to_status_id <> $2 ORDER BY t.id",
        )
        .bind(project)
        .bind(status)
        .fetch_all(&self.db)
        .await?)
    }

    async fn watchers(&self, id: i64) -> Result<Vec<PersonRef>> {
        Ok(sqlx::query_as::<_, PersonRef>(
            "SELECT u.id, u.display_name AS name FROM issue_watchers w JOIN users u ON u.id = w.user_id WHERE w.issue_id = $1 ORDER BY lower(u.display_name)",
        )
        .bind(id)
        .fetch_all(&self.db)
        .await?)
    }

    async fn ids(&self, sql: &str, id: i64) -> Result<Vec<i64>> {
        Ok(sqlx::query_scalar(sql).bind(id).fetch_all(&self.db).await?)
    }

    async fn values(&self, id: i64) -> Result<BTreeMap<String, Value>> {
        let rows: Vec<(i64, sqlx::types::Json<Value>)> =
            sqlx::query_as("SELECT field_id, value FROM issue_values WHERE issue_id = $1")
                .bind(id)
                .fetch_all(&self.db)
                .await?;
        Ok(rows
            .into_iter()
            .map(|(field, value)| (field.to_string(), value.0))
            .collect())
    }

    async fn comments(&self, id: i64) -> Result<Vec<Comment>> {
        let rows: Vec<CommentView> = sqlx::query_as(
            "SELECT c.id, c.author_id, u.display_name AS author_name, c.body AS body_json, c.body_text, c.created_at, c.edited_at
             FROM issue_comments c LEFT JOIN users u ON u.id = c.author_id WHERE c.issue_id = $1 ORDER BY c.id LIMIT 500",
        )
        .bind(id)
        .fetch_all(&self.db)
        .await?;
        Ok(rows
            .into_iter()
            .map(|c| Comment {
                id: c.id,
                author_id: c.author_id,
                author_name: c.author_name,
                body: c.body_json.0,
                body_text: c.body_text,
                created_at: c.created_at,
                edited_at: c.edited_at,
            })
            .collect())
    }

    async fn activity(&self, id: i64) -> Result<Vec<ActivityView>> {
        Ok(sqlx::query_as(
            "SELECT a.id, a.actor_id, u.display_name AS actor_name, a.at, a.field, a.old_value, a.new_value
             FROM issue_activity a LEFT JOIN users u ON u.id = a.actor_id WHERE a.issue_id = $1 ORDER BY a.id DESC LIMIT 300",
        )
        .bind(id)
        .fetch_all(&self.db)
        .await?)
    }

    async fn link_views(&self, user: i64, id: i64) -> Result<Vec<LinkView>> {
        Ok(sqlx::query_as(
            "SELECT l.id, l.kind, (l.from_id = $1) AS outward,
                    p.key || '-' || o.number AS other, o.summary AS other_summary, o.resolved_at IS NOT NULL AS other_resolved
             FROM issue_links l JOIN issues o ON o.id = CASE WHEN l.from_id = $1 THEN l.to_id ELSE l.from_id END
             JOIN projects p ON p.id = o.project_id
             WHERE (l.from_id = $1 OR l.to_id = $1) AND project_role($2, o.project_id) > 0 ORDER BY l.id",
        )
        .bind(id)
        .bind(user)
        .fetch_all(&self.db)
        .await?)
    }

    async fn attachment_views(&self, user: i64, id: i64) -> Result<Vec<AttachmentView>> {
        let rows: Vec<(i64, i64, Option<String>, i64)> = sqlx::query_as(
            "SELECT a.id, a.node_id, u.display_name, a.created_at FROM issue_attachments a
             LEFT JOIN users u ON u.id = a.added_by WHERE a.issue_id = $1 ORDER BY a.id",
        )
        .bind(id)
        .fetch_all(&self.db)
        .await?;
        let mut views = Vec::new();
        for (id, node_id, added_by, created_at) in rows {
            let found = self.files.find(user, node_id).await.ok();
            views.push(AttachmentView {
                id,
                node_id,
                name: found.as_ref().map(|entry| entry.name.clone()),
                size: found.as_ref().map(|entry| entry.node.size),
                accessible: found.is_some(),
                added_by,
                created_at,
            });
        }
        Ok(views)
    }

    pub(crate) async fn lock_issue(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        id: i64,
    ) -> Result<()> {
        sqlx::query_scalar::<_, i64>("SELECT id FROM issues WHERE id = $1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?
            .ok_or(Error::NotFound)?;
        Ok(())
    }
}
