use super::Projects;
use super::activity;
use super::issue_write::{clean_labels, valid_date};
use super::model::{IssueDetail, NewIssue, Role};
use super::rank;
use super::rich;
use crate::secret::unix_now;
use crate::{Error, Result};

pub(super) fn clean_summary(text: &str) -> Result<String> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 255 {
        return Err(Error::invalid("summary", "use 1 to 255 characters"));
    }
    Ok(text.replace('\n', " "))
}

struct Clean {
    summary: String,
    priority: i32,
    description: Option<serde_json::Value>,
    text: String,
    labels: Vec<String>,
}

fn clean_new(input: &NewIssue) -> Result<Clean> {
    let summary = clean_summary(&input.summary)?;
    let priority = input.priority.unwrap_or(3);
    if !(1..=5).contains(&priority) {
        return Err(Error::invalid("priority", "use 1 to 5"));
    }
    if input.due_date.as_deref().is_some_and(|d| !valid_date(d)) {
        return Err(Error::invalid("dueDate", "use YYYY-MM-DD"));
    }
    if input.points.is_some_and(|p| !(0.0..=10_000.0).contains(&p)) {
        return Err(Error::invalid("points", "use a number from 0"));
    }
    let (description, text) = match &input.description {
        Some(doc) => (Some(doc.clone()), rich::plain_text(doc)?),
        None => (None, String::new()),
    };
    Ok(Clean {
        summary,
        priority,
        description,
        text,
        labels: clean_labels(&input.labels)?,
    })
}

async fn reserve(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    project: i64,
    wanted: Option<i64>,
) -> Result<(i64, i64, String)> {
    let number: i64 =
        sqlx::query_scalar("UPDATE projects SET issue_counter = issue_counter + 1 WHERE id = $1 RETURNING issue_counter")
            .bind(project)
            .fetch_one(&mut **tx)
            .await?;
    let last: Option<String> =
        sqlx::query_scalar("SELECT max(rank) FROM issues WHERE project_id = $1")
            .bind(project)
            .fetch_one(&mut **tx)
            .await?;
    let status: i64 = match wanted {
        Some(status) => status,
        None => {
            sqlx::query_scalar(
                "SELECT id FROM statuses WHERE project_id = $1 ORDER BY (category = 'todo') DESC, position LIMIT 1",
            )
            .bind(project)
            .fetch_one(&mut **tx)
            .await?
        }
    };
    Ok((number, status, rank::between(last.as_deref(), None)))
}

impl Projects {
    pub async fn create_issue(
        &self,
        user: i64,
        project: i64,
        input: &NewIssue,
    ) -> Result<IssueDetail> {
        self.require(user, project, Role::Member).await?;
        let clean = clean_new(input)?;
        self.check_references(project, input).await?;
        let mut tx = self.db.begin().await?;
        let (number, status, rank) = reserve(&mut tx, project, input.status_id).await?;
        let now = unix_now();
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO issues (project_id, number, type_id, summary, description, description_text, status_id, priority,
                assignee_id, reporter_id, due_date, points, parent_id, sprint_id, rank, labels, created_at, updated_at, resolved_at, resolution)
             SELECT $1, $2, $3, $4, $5::jsonb, $6, s.id, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $17,
                    CASE WHEN s.category = 'done' THEN $17 END, CASE WHEN s.category = 'done' THEN 'Done' END
             FROM statuses s WHERE s.id = $7 AND s.project_id = $1 RETURNING id",
        )
        .bind(project)
        .bind(number)
        .bind(input.type_id)
        .bind(&clean.summary)
        .bind(clean.description.as_ref().map(ToString::to_string))
        .bind(clean.text)
        .bind(status)
        .bind(clean.priority)
        .bind(input.assignee_id)
        .bind(user)
        .bind(&input.due_date)
        .bind(input.points)
        .bind(input.parent_id)
        .bind(input.sprint_id)
        .bind(rank)
        .bind(&clean.labels)
        .bind(now)
        .fetch_one(&mut *tx)
        .await?;
        self.attach_sets(&mut tx, id, &input.component_ids, &input.version_ids)
            .await?;
        activity::status_entered(&mut tx, id, status).await?;
        activity::log(&mut tx, id, user, "created", None, None).await?;
        let mut watchers = vec![user];
        watchers.extend(input.assignee_id);
        sqlx::query("INSERT INTO issue_watchers (issue_id, user_id) SELECT $1, u FROM unnest($2::bigint[]) u ON CONFLICT DO NOTHING")
            .bind(id)
            .bind(&watchers)
            .execute(&mut *tx)
            .await?;
        if let Some(assignee) = input.assignee_id {
            activity::notify(&mut tx, id, user, "assigned", &[assignee]).await?;
        }
        tx.commit().await?;
        self.issue(user, id).await
    }

    async fn check_references(&self, project: i64, input: &NewIssue) -> Result<()> {
        let level: Option<i32> =
            sqlx::query_scalar("SELECT level FROM issue_types WHERE id = $1 AND project_id = $2")
                .bind(input.type_id)
                .bind(project)
                .fetch_optional(&self.db)
                .await?;
        let level = level.ok_or_else(|| Error::invalid("type", "unknown type"))?;
        if let Some(parent) = input.parent_id {
            self.check_parent(project, parent, level).await?;
        }
        if let Some(assignee) = input.assignee_id {
            self.check_assignee(project, assignee).await?;
        }
        if let Some(sprint) = input.sprint_id {
            self.check_sprint(project, sprint).await?;
        }
        Ok(())
    }

    pub(super) async fn check_parent(
        &self,
        project: i64,
        parent: i64,
        child_level: i32,
    ) -> Result<()> {
        let level: Option<i32> = sqlx::query_scalar(
            "SELECT t.level FROM issues i JOIN issue_types t ON t.id = i.type_id WHERE i.id = $1 AND i.project_id = $2",
        )
        .bind(parent)
        .bind(project)
        .fetch_optional(&self.db)
        .await?;
        match level {
            Some(parent_level) if parent_level + 1 == child_level => Ok(()),
            Some(_) => Err(Error::invalid(
                "parent",
                "this parent cannot hold this type",
            )),
            None => Err(Error::invalid("parent", "unknown parent")),
        }
    }

    pub(super) async fn check_assignee(&self, project: i64, assignee: i64) -> Result<()> {
        let role: i32 = sqlx::query_scalar("SELECT project_role($1, $2)")
            .bind(assignee)
            .bind(project)
            .fetch_one(&self.db)
            .await?;
        if role < Role::Member.level() {
            return Err(Error::invalid("assignee", "not a member of the project"));
        }
        Ok(())
    }

    pub(super) async fn check_sprint(&self, project: i64, sprint: i64) -> Result<()> {
        let found: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM sprints WHERE id = $1 AND project_id = $2 AND state <> 'closed'",
        )
        .bind(sprint)
        .bind(project)
        .fetch_optional(&self.db)
        .await?;
        found
            .map(|_| ())
            .ok_or_else(|| Error::invalid("sprint", "unknown or closed sprint"))
    }

    pub(super) async fn attach_sets(
        &self,
        tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
        id: i64,
        components: &[i64],
        versions: &[i64],
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO issue_components (issue_id, component_id)
             SELECT i.id, c.id FROM issues i JOIN components c ON c.project_id = i.project_id WHERE i.id = $1 AND c.id = ANY($2)",
        )
        .bind(id)
        .bind(components)
        .execute(&mut **tx)
        .await?;
        sqlx::query(
            "INSERT INTO issue_versions (issue_id, version_id)
             SELECT i.id, v.id FROM issues i JOIN fix_versions v ON v.project_id = i.project_id WHERE i.id = $1 AND v.id = ANY($2)",
        )
        .bind(id)
        .bind(versions)
        .execute(&mut **tx)
        .await?;
        Ok(())
    }
}
