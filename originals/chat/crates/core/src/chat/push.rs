use serde_json::Value;
use sqlx::postgres::PgRow;
use sqlx::{FromRow, PgConnection, Row};

use super::Chat;
use super::json_column;
use crate::secret::unix_now;
use crate::{Error, Result};

const MAX_PUSHERS_PER_USER: i64 = 20;
const MAX_RULES_PER_USER: i64 = 1000;
const KINDS: [&str; 5] = ["override", "content", "room", "sender", "underride"];

#[derive(Clone, Debug)]
pub struct NewPusher {
    pub app_id: String,
    pub pushkey: String,
    pub kind: String,
    pub app_display_name: String,
    pub device_display_name: String,
    pub profile_tag: Option<String>,
    pub lang: String,
    pub data: Value,
    pub device_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pusher {
    pub user_id: i64,
    pub app_id: String,
    pub pushkey: String,
    pub kind: String,
    pub app_display_name: String,
    pub device_display_name: String,
    pub profile_tag: Option<String>,
    pub lang: String,
    pub data: Value,
    pub device_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PushRule {
    pub kind: String,
    pub rule_id: String,
    pub is_enabled: bool,
    pub is_default: bool,
    pub conditions: Value,
    pub actions: Value,
    pub pattern: Option<String>,
}

impl FromRow<'_, PgRow> for Pusher {
    fn from_row(row: &PgRow) -> sqlx::Result<Self> {
        Ok(Self {
            user_id: row.try_get("user_id")?,
            app_id: row.try_get("app_id")?,
            pushkey: row.try_get("pushkey")?,
            kind: row.try_get("kind")?,
            app_display_name: row.try_get("app_display_name")?,
            device_display_name: row.try_get("device_display_name")?,
            profile_tag: row.try_get("profile_tag")?,
            lang: row.try_get("lang")?,
            data: json_column(row, "data")?,
            device_id: row.try_get("device_id")?,
        })
    }
}

impl FromRow<'_, PgRow> for PushRule {
    fn from_row(row: &PgRow) -> sqlx::Result<Self> {
        Ok(Self {
            kind: row.try_get("kind")?,
            rule_id: row.try_get("rule_id")?,
            is_enabled: row.try_get("is_enabled")?,
            is_default: row.try_get("is_default")?,
            conditions: json_column(row, "conditions")?,
            actions: json_column(row, "actions")?,
            pattern: row.try_get("pattern")?,
        })
    }
}

const PUSHER_COLUMNS: &str = "user_id, app_id, pushkey, kind, app_display_name, device_display_name, \
     profile_tag, lang, data::text AS data, device_id";

const RULE_COLUMNS: &str = "kind, rule_id, is_enabled, is_default, conditions::text AS conditions, \
     actions::text AS actions, pattern";

async fn order_of(conn: &mut PgConnection, user_id: i64, kind: &str, rule_id: &str) -> Result<i64> {
    Ok(sqlx::query_scalar(
        "SELECT sort_order FROM chat_push_rules WHERE user_id = $1 AND kind = $2 AND rule_id = $3",
    )
    .bind(user_id)
    .bind(kind)
    .bind(rule_id)
    .fetch_one(conn)
    .await?)
}

impl Chat {
    pub async fn set_pusher(&self, user_id: i64, pusher: &NewPusher) -> Result<()> {
        let mut tx = self.db.begin().await?;
        sqlx::query("SELECT pg_advisory_xact_lock(2, $1::int)::text")
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;
        sqlx::query(
            "DELETE FROM chat_pushers WHERE app_id = $1 AND pushkey = $2 AND user_id <> $3",
        )
        .bind(&pusher.app_id)
        .bind(&pusher.pushkey)
        .bind(user_id)
        .execute(&mut *tx)
        .await?;
        let held: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM chat_pushers WHERE user_id = $1 AND NOT (app_id = $2 AND pushkey = $3)",
        )
        .bind(user_id)
        .bind(&pusher.app_id)
        .bind(&pusher.pushkey)
        .fetch_one(&mut *tx)
        .await?;
        if held >= MAX_PUSHERS_PER_USER {
            return Err(Error::Throttled);
        }
        sqlx::query(
            "INSERT INTO chat_pushers (user_id, app_id, pushkey, kind, app_display_name, \
             device_display_name, profile_tag, lang, data, device_id, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9::jsonb, $10, $11) \
             ON CONFLICT (user_id, app_id, pushkey) DO UPDATE SET kind = excluded.kind, \
             app_display_name = excluded.app_display_name, \
             device_display_name = excluded.device_display_name, profile_tag = excluded.profile_tag, \
             lang = excluded.lang, data = excluded.data, device_id = excluded.device_id",
        )
        .bind(user_id)
        .bind(&pusher.app_id)
        .bind(&pusher.pushkey)
        .bind(&pusher.kind)
        .bind(&pusher.app_display_name)
        .bind(&pusher.device_display_name)
        .bind(&pusher.profile_tag)
        .bind(&pusher.lang)
        .bind(pusher.data.to_string())
        .bind(&pusher.device_id)
        .bind(unix_now())
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn remove_pusher(&self, user_id: i64, app_id: &str, pushkey: &str) -> Result<()> {
        sqlx::query("DELETE FROM chat_pushers WHERE user_id = $1 AND app_id = $2 AND pushkey = $3")
            .bind(user_id)
            .bind(app_id)
            .bind(pushkey)
            .execute(&self.db)
            .await?;
        Ok(())
    }

    pub async fn pushers(&self, user_id: i64) -> Result<Vec<Pusher>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {PUSHER_COLUMNS} FROM chat_pushers WHERE user_id = $1 ORDER BY created_at, app_id, pushkey"
        ))
        .bind(user_id)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn push_rules(&self, user_id: i64) -> Result<Vec<PushRule>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {RULE_COLUMNS} FROM chat_push_rules WHERE user_id = $1 \
             ORDER BY array_position($2::text[], kind), sort_order, rule_id"
        ))
        .bind(user_id)
        .bind(KINDS.map(str::to_owned).as_slice())
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn put_push_rule(
        &self,
        user_id: i64,
        rule: &PushRule,
        before: Option<&str>,
        after: Option<&str>,
    ) -> Result<()> {
        if !KINDS.contains(&rule.kind.as_str()) {
            return Err(Error::invalid("kind", "unknown push rule kind"));
        }
        let mut tx = self.db.begin().await?;
        sqlx::query("SELECT pg_advisory_xact_lock(3, $1::int)::text")
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;
        let held: i64 =
            sqlx::query_scalar("SELECT count(*) FROM chat_push_rules WHERE user_id = $1")
                .bind(user_id)
                .fetch_one(&mut *tx)
                .await?;
        if held >= MAX_RULES_PER_USER {
            return Err(Error::Throttled);
        }
        let slot = match (before, after) {
            (Some(anchor), _) => {
                let slot = order_of(&mut tx, user_id, &rule.kind, anchor).await?;
                shift(&mut tx, user_id, &rule.kind, slot).await?;
                slot
            }
            (None, Some(anchor)) => {
                let slot = order_of(&mut tx, user_id, &rule.kind, anchor).await? + 1;
                shift(&mut tx, user_id, &rule.kind, slot).await?;
                slot
            }
            (None, None) => sqlx::query_scalar(
                "SELECT COALESCE(min(sort_order), 1) - 1 FROM chat_push_rules WHERE user_id = $1 AND kind = $2",
            )
            .bind(user_id)
            .bind(&rule.kind)
            .fetch_one(&mut *tx)
            .await?,
        };
        sqlx::query(
            "INSERT INTO chat_push_rules (user_id, kind, rule_id, sort_order, is_enabled, is_default, \
             conditions, actions, pattern) VALUES ($1, $2, $3, $4, $5, $6, $7::jsonb, $8::jsonb, $9) \
             ON CONFLICT (user_id, kind, rule_id) DO UPDATE SET sort_order = excluded.sort_order, \
             is_enabled = excluded.is_enabled, conditions = excluded.conditions, \
             actions = excluded.actions, pattern = excluded.pattern",
        )
        .bind(user_id)
        .bind(&rule.kind)
        .bind(&rule.rule_id)
        .bind(slot)
        .bind(rule.is_enabled)
        .bind(rule.is_default)
        .bind(rule.conditions.to_string())
        .bind(rule.actions.to_string())
        .bind(&rule.pattern)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn set_push_rule_enabled(
        &self,
        user_id: i64,
        kind: &str,
        rule_id: &str,
        is_enabled: bool,
    ) -> Result<()> {
        let changed = sqlx::query(
            "UPDATE chat_push_rules SET is_enabled = $4 WHERE user_id = $1 AND kind = $2 AND rule_id = $3",
        )
        .bind(user_id)
        .bind(kind)
        .bind(rule_id)
        .bind(is_enabled)
        .execute(&self.db)
        .await?;
        if changed.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    pub async fn delete_push_rule(&self, user_id: i64, kind: &str, rule_id: &str) -> Result<()> {
        let removed = sqlx::query(
            "DELETE FROM chat_push_rules WHERE user_id = $1 AND kind = $2 AND rule_id = $3 AND NOT is_default",
        )
        .bind(user_id)
        .bind(kind)
        .bind(rule_id)
        .execute(&self.db)
        .await?;
        if removed.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }
}

async fn shift(conn: &mut PgConnection, user_id: i64, kind: &str, from: i64) -> Result<()> {
    sqlx::query(
        "UPDATE chat_push_rules SET sort_order = sort_order + 1 \
         WHERE user_id = $1 AND kind = $2 AND sort_order >= $3",
    )
    .bind(user_id)
    .bind(kind)
    .bind(from)
    .execute(conn)
    .await?;
    Ok(())
}
