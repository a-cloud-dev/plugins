use serde::Serialize;
use sqlx::{Postgres, QueryBuilder};

use super::Projects;
use super::issue_read::ROW_SELECT;
use super::model::IssueRow;
use super::query::{self, Context};
use super::search::scoped;
use crate::secret::unix_now;
use crate::{Error, Result};

const MAX_GADGETS: i64 = 20;
const LIST_ROWS: i64 = 10;

#[derive(Clone, Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Gadget {
    pub id: i64,
    pub title: String,
    pub kind: String,
    pub query: String,
    pub group_by: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Bucket {
    pub label: String,
    pub count: i64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GadgetData {
    pub gadget: Gadget,
    pub total: i64,
    pub issues: Vec<IssueRow>,
    pub buckets: Vec<Bucket>,
    pub error: Option<String>,
}

fn group_expression(group_by: &str) -> &'static str {
    match group_by {
        "priority" => "i.priority::text",
        "assignee" => "COALESCE(a.display_name, '')",
        "type" => "(SELECT name FROM issue_types WHERE id = i.type_id)",
        _ => "(SELECT name FROM statuses WHERE id = i.status_id)",
    }
}

impl Projects {
    pub async fn dashboard(&self, user: i64) -> Result<Vec<GadgetData>> {
        let gadgets: Vec<Gadget> = sqlx::query_as(
            "SELECT id, title, kind, query, group_by FROM dashboard_gadgets WHERE user_id = $1 ORDER BY position, id",
        )
        .bind(user)
        .fetch_all(&self.db)
        .await?;
        let mut data = Vec::with_capacity(gadgets.len());
        for gadget in gadgets {
            data.push(match self.gadget_data(user, &gadget).await {
                Ok(found) => found,
                Err(Error::Invalid { reason, .. }) => GadgetData {
                    gadget,
                    total: 0,
                    issues: Vec::new(),
                    buckets: Vec::new(),
                    error: Some(reason),
                },
                Err(other) => return Err(other),
            });
        }
        Ok(data)
    }

    async fn gadget_data(&self, user: i64, gadget: &Gadget) -> Result<GadgetData> {
        let parsed = query::parse(&gadget.query)?;
        let ctx = Context {
            user,
            now: unix_now(),
        };
        let mut count = QueryBuilder::<Postgres>::new(
            "SELECT count(*) FROM issues i JOIN projects p ON p.id = i.project_id LEFT JOIN users a ON a.id = i.assignee_id LEFT JOIN issues par ON par.id = i.parent_id",
        );
        scoped(&mut count, user, &parsed, &ctx)?;
        let total: i64 = count.build_query_scalar().fetch_one(&self.db).await?;
        let mut issues = Vec::new();
        let mut buckets = Vec::new();
        if gadget.kind == "list" {
            let mut rows = QueryBuilder::<Postgres>::new(ROW_SELECT);
            scoped(&mut rows, user, &parsed, &ctx)?;
            query::order_by(&mut rows, &parsed.order)?;
            rows.push(" LIMIT ");
            rows.push_bind(LIST_ROWS);
            issues = rows.build_query_as().fetch_all(&self.db).await?;
        } else {
            let expression = group_expression(gadget.group_by.as_deref().unwrap_or("status"));
            let mut grouped = QueryBuilder::<Postgres>::new(format!(
                "SELECT {expression} AS label, count(*) AS count FROM issues i JOIN projects p ON p.id = i.project_id LEFT JOIN users a ON a.id = i.assignee_id LEFT JOIN issues par ON par.id = i.parent_id"
            ));
            scoped(&mut grouped, user, &parsed, &ctx)?;
            grouped.push(" GROUP BY 1 ORDER BY 2 DESC, 1 LIMIT 12");
            let found: Vec<(Option<String>, i64)> =
                grouped.build_query_as().fetch_all(&self.db).await?;
            buckets = found
                .into_iter()
                .map(|(label, count)| Bucket {
                    label: label.unwrap_or_default(),
                    count,
                })
                .collect();
        }
        Ok(GadgetData {
            gadget: gadget.clone(),
            total,
            issues,
            buckets,
            error: None,
        })
    }

    pub async fn add_gadget(
        &self,
        user: i64,
        title: &str,
        kind: &str,
        text: &str,
        group_by: Option<&str>,
    ) -> Result<Gadget> {
        let title = title.trim();
        if title.is_empty() || title.chars().count() > 100 {
            return Err(Error::invalid(
                "title",
                "name the gadget in up to 100 characters",
            ));
        }
        if !matches!(kind, "list" | "count") {
            return Err(Error::invalid("kind", "a gadget is a list or a count"));
        }
        if let Some(group) = group_by
            && !matches!(group, "status" | "priority" | "assignee" | "type")
        {
            return Err(Error::invalid(
                "groupBy",
                "group by status, priority, assignee or type",
            ));
        }
        query::parse(text)?;
        let count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM dashboard_gadgets WHERE user_id = $1")
                .bind(user)
                .fetch_one(&self.db)
                .await?;
        if count >= MAX_GADGETS {
            return Err(Error::invalid(
                "gadget",
                "a dashboard holds at most 20 gadgets",
            ));
        }
        Ok(sqlx::query_as(
            "INSERT INTO dashboard_gadgets (user_id, title, kind, query, group_by, position, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7) RETURNING id, title, kind, query, group_by",
        )
        .bind(user)
        .bind(title)
        .bind(kind)
        .bind(text.trim())
        .bind(if kind == "count" { group_by.or(Some("status")) } else { None })
        .bind(i32::try_from(count).unwrap_or(0))
        .bind(unix_now())
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn delete_gadget(&self, user: i64, id: i64) -> Result<()> {
        let done = sqlx::query("DELETE FROM dashboard_gadgets WHERE id = $1 AND user_id = $2")
            .bind(id)
            .bind(user)
            .execute(&self.db)
            .await?;
        if done.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }
}
