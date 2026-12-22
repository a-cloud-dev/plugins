use super::Mail;
use super::summary::Summary;
use crate::{Error, Result};

const MAX_RULES: i64 = 100;
const MAX_CONTAINS_CHARS: usize = 200;

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct Rule {
    pub id: i64,
    pub user_id: i64,
    pub position: i64,
    pub field: String,
    pub contains: String,
    pub action: String,
    pub target_id: Option<i64>,
    pub is_enabled: bool,
}

#[derive(Clone, Debug)]
pub struct NewRule {
    pub field: String,
    pub contains: String,
    pub action: String,
    pub target_id: Option<i64>,
    pub is_enabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Verdict {
    pub mailbox_id: Option<i64>,
    pub seen: bool,
    pub flagged: bool,
}

fn haystack<'a>(rule: &Rule, summary: &'a Summary) -> [&'a str; 2] {
    match rule.field.as_str() {
        "from" => [&summary.from_text, &summary.from_address],
        "to" => [&summary.to_text, &summary.cc_text],
        _ => [&summary.subject, ""],
    }
}

pub(crate) fn evaluate(rules: &[Rule], summary: &Summary) -> Verdict {
    let mut verdict = Verdict::default();
    for rule in rules.iter().filter(|rule| rule.is_enabled) {
        let needle = rule.contains.to_lowercase();
        if !haystack(rule, summary)
            .iter()
            .any(|text| text.to_lowercase().contains(&needle))
        {
            continue;
        }
        match rule.action.as_str() {
            "move" if verdict.mailbox_id.is_none() => verdict.mailbox_id = rule.target_id,
            "read" => verdict.seen = true,
            "star" => verdict.flagged = true,
            _ => {}
        }
    }
    verdict
}

fn check(new: &NewRule) -> Result<()> {
    let contains = new.contains.trim();
    if contains.is_empty() || contains.chars().count() > MAX_CONTAINS_CHARS {
        return Err(Error::invalid("contains", "use 1 to 200 characters"));
    }
    if !matches!(new.field.as_str(), "from" | "to" | "subject")
        || !matches!(new.action.as_str(), "move" | "read" | "star")
        || (new.action == "move") != new.target_id.is_some()
    {
        return Err(Error::invalid("rule", "the rule is not usable"));
    }
    Ok(())
}

impl Mail {
    pub async fn rules(&self, user_id: i64) -> Result<Vec<Rule>> {
        Ok(sqlx::query_as(
            "SELECT id, user_id, position, field, contains, action, target_id, is_enabled \
             FROM mail_rules WHERE user_id = $1 ORDER BY position, id",
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn add_rule(&self, user_id: i64, new: &NewRule) -> Result<Rule> {
        check(new)?;
        if let Some(target) = new.target_id {
            self.require_mailbox(user_id, target).await?;
        }
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM mail_rules WHERE user_id = $1")
            .bind(user_id)
            .fetch_one(&self.db)
            .await?;
        if count >= MAX_RULES {
            return Err(Error::QuotaExceeded);
        }
        Ok(sqlx::query_as(
            "INSERT INTO mail_rules (user_id, position, field, contains, action, target_id, is_enabled) \
             VALUES ($1, $2, $3, $4, $5, $6, $7) \
             RETURNING id, user_id, position, field, contains, action, target_id, is_enabled",
        )
        .bind(user_id)
        .bind(count)
        .bind(&new.field)
        .bind(new.contains.trim())
        .bind(&new.action)
        .bind(new.target_id)
        .bind(new.is_enabled)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn update_rule(&self, user_id: i64, id: i64, new: &NewRule) -> Result<Rule> {
        check(new)?;
        if let Some(target) = new.target_id {
            self.require_mailbox(user_id, target).await?;
        }
        sqlx::query_as(
            "UPDATE mail_rules SET field = $3, contains = $4, action = $5, target_id = $6, is_enabled = $7 \
             WHERE user_id = $1 AND id = $2 \
             RETURNING id, user_id, position, field, contains, action, target_id, is_enabled",
        )
        .bind(user_id)
        .bind(id)
        .bind(&new.field)
        .bind(new.contains.trim())
        .bind(&new.action)
        .bind(new.target_id)
        .bind(new.is_enabled)
        .fetch_optional(&self.db)
        .await?
        .ok_or(Error::NotFound)
    }

    pub async fn delete_rule(&self, user_id: i64, id: i64) -> Result<()> {
        let done = sqlx::query("DELETE FROM mail_rules WHERE user_id = $1 AND id = $2")
            .bind(user_id)
            .bind(id)
            .execute(&self.db)
            .await?;
        if done.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }
}
