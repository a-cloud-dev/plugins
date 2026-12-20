use serde::Serialize;
use serde_json::json;

use super::Projects;
use super::model::{IssuePatch, Role};
use crate::secret::unix_now;
use crate::{Error, Result};

const MAX_RULES: i64 = 50;

#[derive(Clone, Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Rule {
    pub id: i64,
    pub project_id: i64,
    pub name: String,
    pub event: String,
    pub to_status_id: Option<i64>,
    pub action: String,
    pub argument: String,
    pub created_by: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct NewRule {
    pub name: String,
    pub event: String,
    pub to_status_id: Option<i64>,
    pub action: String,
    pub argument: String,
}

const COLUMNS: &str = "id, project_id, name, event, to_status_id, action, argument, created_by";

impl Projects {
    pub async fn rules(&self, user: i64, project: i64) -> Result<Vec<Rule>> {
        self.require(user, project, Role::Admin).await?;
        Ok(sqlx::query_as(&format!(
            "SELECT {COLUMNS} FROM project_rules WHERE project_id = $1 ORDER BY id"
        ))
        .bind(project)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn add_rule(&self, user: i64, project: i64, rule: &NewRule) -> Result<Rule> {
        self.require(user, project, Role::Admin).await?;
        self.check_rule(project, rule).await?;
        let count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM project_rules WHERE project_id = $1")
                .bind(project)
                .fetch_one(&self.db)
                .await?;
        if count >= MAX_RULES {
            return Err(Error::invalid("rule", "a project holds at most 50 rules"));
        }
        Ok(sqlx::query_as(&format!(
            "INSERT INTO project_rules (project_id, name, event, to_status_id, action, argument, created_by, created_at)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING {COLUMNS}"
        ))
        .bind(project)
        .bind(rule.name.trim())
        .bind(&rule.event)
        .bind(rule.to_status_id)
        .bind(&rule.action)
        .bind(rule.argument.trim())
        .bind(user)
        .bind(unix_now())
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn delete_rule(&self, user: i64, id: i64) -> Result<()> {
        let project: Option<i64> =
            sqlx::query_scalar("SELECT project_id FROM project_rules WHERE id = $1")
                .bind(id)
                .fetch_optional(&self.db)
                .await?;
        let project = project.ok_or(Error::NotFound)?;
        self.require(user, project, Role::Admin).await?;
        sqlx::query("DELETE FROM project_rules WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    async fn check_rule(&self, project: i64, rule: &NewRule) -> Result<()> {
        let argument = rule.argument.trim();
        if rule.name.trim().is_empty() || rule.name.chars().count() > 100 {
            return Err(Error::invalid(
                "name",
                "name the rule in up to 100 characters",
            ));
        }
        if !matches!(rule.event.as_str(), "created" | "moved") {
            return Err(Error::invalid("event", "a rule runs on created or moved"));
        }
        if rule.event == "created" && rule.to_status_id.is_some() {
            return Err(Error::invalid("status", "only moved rules name a status"));
        }
        if let Some(status) = rule.to_status_id {
            let known: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM statuses WHERE id = $1 AND project_id = $2)",
            )
            .bind(status)
            .bind(project)
            .fetch_one(&self.db)
            .await?;
            if !known {
                return Err(Error::invalid("status", "unknown status"));
            }
        }
        self.check_argument(project, &rule.action, argument).await
    }

    async fn check_argument(&self, project: i64, action: &str, argument: &str) -> Result<()> {
        match action {
            "assign" => {
                let member = argument.parse::<i64>().ok().map(|id| (id, project));
                let allowed: bool = match member {
                    Some((id, project)) => {
                        sqlx::query_scalar("SELECT project_role($1, $2) >= 2")
                            .bind(id)
                            .bind(project)
                            .fetch_one(&self.db)
                            .await?
                    }
                    None => false,
                };
                if !allowed {
                    return Err(Error::invalid("argument", "choose a member who may edit"));
                }
            }
            "priority" => {
                if !matches!(argument.parse::<i32>(), Ok(1..=5)) {
                    return Err(Error::invalid("argument", "priority is 1 to 5"));
                }
            }
            "label" => {
                if argument.is_empty()
                    || argument.chars().count() > 50
                    || argument.contains(char::is_whitespace)
                {
                    return Err(Error::invalid("argument", "a label is one word"));
                }
            }
            "comment" => {
                if argument.is_empty() || argument.chars().count() > 1000 {
                    return Err(Error::invalid("argument", "write up to 1000 characters"));
                }
            }
            "plugin" => {
                let valid = argument
                    .split_once(':')
                    .is_some_and(|(plugin, hook)| !plugin.is_empty() && !hook.is_empty());
                if !valid || argument.len() > 128 {
                    return Err(Error::invalid(
                        "argument",
                        "plugin action must be plugin_id:action",
                    ));
                }
            }
            _ => return Err(Error::invalid("action", "unknown action")),
        }
        Ok(())
    }

    pub async fn apply_rules(&self, issue: i64, event: &str) -> Result<usize> {
        let rules: Vec<Rule> = sqlx::query_as(&format!(
            "SELECT {} FROM project_rules r JOIN issues i ON i.project_id = r.project_id
             WHERE i.id = $1 AND r.event = $2 AND (r.to_status_id IS NULL OR r.to_status_id = i.status_id)
             ORDER BY r.id",
            COLUMNS
                .split(", ")
                .map(|column| format!("r.{column}"))
                .collect::<Vec<_>>()
                .join(", ")
        ))
        .bind(issue)
        .bind(event)
        .fetch_all(&self.db)
        .await?;
        let mut applied = 0;
        for rule in rules {
            let Some(author) = rule.created_by else {
                continue;
            };
            match self.apply_rule(author, issue, &rule).await {
                Ok(()) => applied += 1,
                Err(error) => {
                    tracing::warn!(rule = rule.id, issue, %error, "a project rule could not run");
                }
            }
        }
        Ok(applied)
    }

    pub async fn add_label(&self, user: i64, issue: i64, label: &str) -> Result<()> {
        let current = self.row(issue).await?;
        if current.labels.iter().any(|existing| existing == label) {
            return Ok(());
        }
        let mut labels = current.labels;
        labels.push(label.to_owned());
        let patch = IssuePatch {
            labels: Some(labels),
            ..IssuePatch::default()
        };
        self.update_issue(user, issue, &patch).await.map(drop)
    }

    async fn apply_rule(&self, author: i64, issue: i64, rule: &Rule) -> Result<()> {
        match rule.action.as_str() {
            "assign" => {
                let patch = IssuePatch {
                    assignee_id: Some(rule.argument.parse().ok()),
                    ..IssuePatch::default()
                };
                self.update_issue(author, issue, &patch).await.map(drop)
            }
            "priority" => {
                let patch = IssuePatch {
                    priority: rule.argument.parse().ok(),
                    ..IssuePatch::default()
                };
                self.update_issue(author, issue, &patch).await.map(drop)
            }
            "label" => self.add_label(author, issue, &rule.argument).await,
            "plugin" => {
                if let Some((plugin_id, event_type)) = rule.argument.split_once(':') {
                    let payload = json!({
                        "projectId": rule.project_id,
                        "issueId": issue,
                        "ruleId": rule.id,
                        "event": rule.event,
                        "actorId": author,
                    });
                    sqlx::query(
                        "INSERT INTO plugin_events_outbox (plugin_id, target_zone, event_type, payload_json, next_run_at) \
                         VALUES ($1, 'vpn', $2, $3, $4)",
                    )
                    .bind(plugin_id)
                    .bind(event_type)
                    .bind(payload)
                    .bind(unix_now())
                    .execute(&self.db)
                    .await?;
                }
                Ok(())
            }
            _ => {
                let body = json!({"type": "doc", "content": [{"type": "paragraph", "content": [{"type": "text", "text": rule.argument}]}]});
                self.add_comment(author, issue, &body).await.map(drop)
            }
        }
    }
}
