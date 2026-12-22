use std::collections::BTreeMap;

use serde_json::Value;
use sqlx::Row;

use super::Chat;
use super::json_column;
use crate::secret::unix_now;
use crate::{Error, Result};

const MAX_ONE_TIME_KEYS: i64 = 1000;

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceKeys {
    pub device_id: String,
    pub display_name: String,
    pub keys: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OneTimeKey {
    pub algorithm: String,
    pub key_id: String,
    pub key: Value,
}

pub type FallbackKey = OneTimeKey;

#[derive(Clone, Debug, PartialEq)]
pub struct ClaimedKey {
    pub algorithm: String,
    pub key_id: String,
    pub key: Value,
    pub is_fallback: bool,
}

impl Chat {
    pub async fn upload_device_keys(
        &self,
        user_id: i64,
        device_id: &str,
        keys: &Value,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO chat_device_keys (user_id, device_id, keys, updated_at) \
             VALUES ($1, $2, $3::jsonb, $4) \
             ON CONFLICT (user_id, device_id) DO UPDATE SET keys = excluded.keys, \
             updated_at = excluded.updated_at WHERE chat_device_keys.keys <> excluded.keys",
        )
        .bind(user_id)
        .bind(device_id)
        .bind(keys.to_string())
        .bind(unix_now())
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn device_keys(
        &self,
        user_id: i64,
        only: Option<&[String]>,
    ) -> Result<Vec<DeviceKeys>> {
        let rows = sqlx::query(
            "SELECT k.device_id, d.display_name, k.keys::text AS keys FROM chat_device_keys k \
             JOIN chat_devices d ON d.user_id = k.user_id AND d.device_id = k.device_id \
             WHERE k.user_id = $1 AND ($2::text[] IS NULL OR k.device_id = ANY($2)) \
             ORDER BY k.device_id",
        )
        .bind(user_id)
        .bind(only)
        .fetch_all(&self.db)
        .await?;
        rows.iter()
            .map(|row| {
                Ok(DeviceKeys {
                    device_id: row.try_get("device_id")?,
                    display_name: row.try_get("display_name")?,
                    keys: json_column(row, "keys")?,
                })
            })
            .collect::<sqlx::Result<_>>()
            .map_err(Error::from)
    }

    pub async fn upload_one_time_keys(
        &self,
        user_id: i64,
        device_id: &str,
        keys: &[OneTimeKey],
    ) -> Result<BTreeMap<String, i64>> {
        let mut tx = self.db.begin().await?;
        let held: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM chat_one_time_keys WHERE user_id = $1 AND device_id = $2",
        )
        .bind(user_id)
        .bind(device_id)
        .fetch_one(&mut *tx)
        .await?;
        if held + i64::try_from(keys.len()).unwrap_or(i64::MAX) > MAX_ONE_TIME_KEYS {
            return Err(Error::invalid(
                "one_time_keys",
                "too many keys on the server",
            ));
        }
        for key in keys {
            sqlx::query(
                "INSERT INTO chat_one_time_keys (user_id, device_id, algorithm, key_id, key) \
                 VALUES ($1, $2, $3, $4, $5::jsonb) ON CONFLICT DO NOTHING",
            )
            .bind(user_id)
            .bind(device_id)
            .bind(&key.algorithm)
            .bind(&key.key_id)
            .bind(key.key.to_string())
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        self.one_time_key_counts(user_id, device_id).await
    }

    pub async fn one_time_key_counts(
        &self,
        user_id: i64,
        device_id: &str,
    ) -> Result<BTreeMap<String, i64>> {
        let rows: Vec<(String, i64)> = sqlx::query_as(
            "SELECT algorithm, count(*) FROM chat_one_time_keys \
             WHERE user_id = $1 AND device_id = $2 GROUP BY algorithm",
        )
        .bind(user_id)
        .bind(device_id)
        .fetch_all(&self.db)
        .await?;
        Ok(rows.into_iter().collect())
    }

    pub async fn set_fallback_keys(
        &self,
        user_id: i64,
        device_id: &str,
        keys: &[FallbackKey],
    ) -> Result<()> {
        let mut tx = self.db.begin().await?;
        for key in keys {
            sqlx::query(
                "INSERT INTO chat_fallback_keys (user_id, device_id, algorithm, key_id, key) \
                 VALUES ($1, $2, $3, $4, $5::jsonb) \
                 ON CONFLICT (user_id, device_id, algorithm) DO UPDATE SET \
                 key_id = excluded.key_id, key = excluded.key, is_used = FALSE \
                 WHERE chat_fallback_keys.key_id <> excluded.key_id",
            )
            .bind(user_id)
            .bind(device_id)
            .bind(&key.algorithm)
            .bind(&key.key_id)
            .bind(key.key.to_string())
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn unused_fallback_algorithms(
        &self,
        user_id: i64,
        device_id: &str,
    ) -> Result<Vec<String>> {
        Ok(sqlx::query_scalar(
            "SELECT algorithm FROM chat_fallback_keys \
             WHERE user_id = $1 AND device_id = $2 AND NOT is_used ORDER BY algorithm",
        )
        .bind(user_id)
        .bind(device_id)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn claim_key(
        &self,
        user_id: i64,
        device_id: &str,
        algorithm: &str,
    ) -> Result<Option<ClaimedKey>> {
        let one_time = sqlx::query(
            "DELETE FROM chat_one_time_keys WHERE id = ( \
               SELECT id FROM chat_one_time_keys \
               WHERE user_id = $1 AND device_id = $2 AND algorithm = $3 \
               ORDER BY id LIMIT 1 FOR UPDATE SKIP LOCKED) \
             RETURNING key_id, key::text AS key",
        )
        .bind(user_id)
        .bind(device_id)
        .bind(algorithm)
        .fetch_optional(&self.db)
        .await?;
        if let Some(row) = one_time {
            return Ok(Some(claimed(&row, algorithm, false)?));
        }
        let fallback = sqlx::query(
            "UPDATE chat_fallback_keys SET is_used = TRUE \
             WHERE user_id = $1 AND device_id = $2 AND algorithm = $3 \
             RETURNING key_id, key::text AS key",
        )
        .bind(user_id)
        .bind(device_id)
        .bind(algorithm)
        .fetch_optional(&self.db)
        .await?;
        fallback
            .map(|row| claimed(&row, algorithm, true))
            .transpose()
    }
}

fn claimed(row: &sqlx::postgres::PgRow, algorithm: &str, is_fallback: bool) -> Result<ClaimedKey> {
    Ok(ClaimedKey {
        algorithm: algorithm.to_owned(),
        key_id: row.try_get("key_id")?,
        key: json_column(row, "key")?,
        is_fallback,
    })
}
