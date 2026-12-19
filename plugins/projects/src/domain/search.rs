use serde::Serialize;
use sqlx::{Postgres, QueryBuilder};

use super::MAX_PAGE;
use super::Projects;
use super::issue_read::ROW_SELECT;
use super::model::IssueRow;
use super::query::{self, Context};
use crate::Result;
use crate::secret::unix_now;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Page {
    pub issues: Vec<IssueRow>,
    pub total: i64,
}

#[derive(Clone, Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct IssueHit {
    pub id: i64,
    pub key: String,
    pub summary: String,
    pub project_name: String,
    pub resolved: bool,
}

pub struct Search<'a> {
    pub query: &'a str,
    pub offset: usize,
    pub limit: usize,
}

pub(super) fn scoped<'a>(
    builder: &mut QueryBuilder<'a, Postgres>,
    user: i64,
    parsed: &query::Query,
    ctx: &Context,
) -> Result<()> {
    builder.push(" WHERE i.project_id IN (SELECT visible_projects(");
    builder.push_bind(user);
    builder.push("))");
    if let Some(filter) = &parsed.filter {
        builder.push(" AND (");
        query::write_where(builder, filter, ctx)?;
        builder.push(")");
    }
    Ok(())
}

impl Projects {
    pub async fn search(&self, user: i64, search: &Search<'_>) -> Result<Page> {
        let parsed = query::parse(search.query)?;
        let ctx = Context {
            user,
            now: unix_now(),
        };
        let limit = search.limit.clamp(1, MAX_PAGE);
        let mut count = QueryBuilder::<Postgres>::new(
            "SELECT count(*) FROM issues i JOIN projects p ON p.id = i.project_id LEFT JOIN users a ON a.id = i.assignee_id LEFT JOIN issues par ON par.id = i.parent_id",
        );
        scoped(&mut count, user, &parsed, &ctx)?;
        let total: i64 = count.build_query_scalar().fetch_one(&self.db).await?;
        let mut rows = QueryBuilder::<Postgres>::new(ROW_SELECT);
        scoped(&mut rows, user, &parsed, &ctx)?;
        query::order_by(&mut rows, &parsed.order)?;
        rows.push(" LIMIT ");
        rows.push_bind(i64::try_from(limit).unwrap_or(50));
        rows.push(" OFFSET ");
        rows.push_bind(i64::try_from(search.offset.min(100_000)).unwrap_or(0));
        let issues = rows
            .build_query_as::<IssueRow>()
            .fetch_all(&self.db)
            .await?;
        Ok(Page { issues, total })
    }

    pub async fn quick_search(&self, user: i64, text: &str, limit: usize) -> Result<Vec<IssueHit>> {
        let text: String = text.trim().chars().take(100).collect();
        if text.is_empty() {
            return Ok(Vec::new());
        }
        Ok(sqlx::query_as(
            "SELECT i.id, p.key || '-' || i.number AS key, i.summary, p.name AS project_name, i.resolved_at IS NOT NULL AS resolved
             FROM issues i JOIN projects p ON p.id = i.project_id
             WHERE i.project_id IN (SELECT visible_projects($1))
               AND (upper(p.key || '-' || i.number) = upper($2) OR position(lower($2) in lower(i.summary)) > 0)
             ORDER BY (upper(p.key || '-' || i.number) = upper($2)) DESC, (i.resolved_at IS NULL) DESC, i.updated_at DESC LIMIT $3",
        )
        .bind(user)
        .bind(&text)
        .bind(i64::try_from(limit.clamp(1, 50)).unwrap_or(5))
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn mentionable(
        &self,
        user: i64,
        project: i64,
        text: &str,
    ) -> Result<Vec<(i64, String, String)>> {
        self.require(user, project, super::Role::Viewer).await?;
        Ok(sqlx::query_as(
            "SELECT u.id, u.username, u.display_name FROM users u
             WHERE NOT u.is_disabled AND project_role(u.id, $1) > 0
               AND (position(lower($2) in lower(u.username)) > 0 OR position(lower($2) in lower(u.display_name)) > 0)
             ORDER BY lower(u.display_name) LIMIT 8",
        )
        .bind(project)
        .bind(text.chars().take(50).collect::<String>())
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn member_candidates(
        &self,
        user: i64,
        project: i64,
        text: &str,
    ) -> Result<(Vec<(i64, String, String)>, Vec<(i64, String)>)> {
        self.require(user, project, super::Role::Admin).await?;
        let text: String = text.chars().take(50).collect();
        let people = sqlx::query_as(
            "SELECT u.id, u.username, u.display_name FROM users u
             WHERE NOT u.is_disabled
               AND NOT EXISTS (SELECT 1 FROM project_members m WHERE m.project_id = $1 AND m.user_id = u.id)
               AND (position(lower($2) in lower(u.username)) > 0 OR position(lower($2) in lower(u.display_name)) > 0)
             ORDER BY lower(u.display_name) LIMIT 20",
        )
        .bind(project)
        .bind(&text)
        .fetch_all(&self.db)
        .await?;
        let groups = sqlx::query_as(
            "SELECT g.id, g.name FROM groups g
             WHERE NOT EXISTS (SELECT 1 FROM project_members m WHERE m.project_id = $1 AND m.group_id = g.id)
               AND position(lower($2) in lower(g.name)) > 0
             ORDER BY lower(g.name) LIMIT 20",
        )
        .bind(project)
        .bind(&text)
        .fetch_all(&self.db)
        .await?;
        Ok((people, groups))
    }
}
