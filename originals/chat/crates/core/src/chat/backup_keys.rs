use serde_json::Value;
use sqlx::{PgConnection, Row};

use super::Chat;
use super::json_column;
use crate::secret::unix_now;
use crate::{Error, Result};

#[derive(Clone, Debug, PartialEq)]
pub struct BackupVersion {
    pub version: i64,
    pub algorithm: String,
    pub auth_data: Value,
    pub etag: i64,
    pub count: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BackupStatus {
    pub etag: i64,
    pub count: i64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BackupKey {
    pub room_id: String,
    pub session_id: String,
    pub first_message_index: i64,
    pub forwarded_count: i64,
    pub is_verified: bool,
    pub session_data: Value,
}

const VERSION: &str = "SELECT v.version, v.algorithm, v.auth_data::text AS auth_data, v.etag, \
     (SELECT count(*) FROM chat_key_backup_keys k WHERE k.version = v.version) AS count \
     FROM chat_key_backup_versions v WHERE v.user_id = $1 AND ($2::bigint IS NULL OR v.version = $2) \
     ORDER BY v.version DESC LIMIT 1";

async fn own_version(conn: &mut PgConnection, user_id: i64, version: i64) -> Result<()> {
    let owned: Option<i64> = sqlx::query_scalar(
        "SELECT version FROM chat_key_backup_versions WHERE version = $1 AND user_id = $2 FOR UPDATE",
    )
    .bind(version)
    .bind(user_id)
    .fetch_optional(conn)
    .await?;
    owned.map(|_| ()).ok_or(Error::NotFound)
}

async fn status(conn: &mut PgConnection, version: i64) -> Result<BackupStatus> {
    let (etag, count): (i64, i64) = sqlx::query_as(
        "UPDATE chat_key_backup_versions v SET etag = etag + 1 WHERE version = $1 \
         RETURNING etag, (SELECT count(*) FROM chat_key_backup_keys k WHERE k.version = v.version)",
    )
    .bind(version)
    .fetch_one(conn)
    .await?;
    Ok(BackupStatus { etag, count })
}

impl Chat {
    pub async fn create_backup_version(
        &self,
        user_id: i64,
        algorithm: &str,
        auth_data: &Value,
    ) -> Result<i64> {
        Ok(sqlx::query_scalar(
            "INSERT INTO chat_key_backup_versions (user_id, algorithm, auth_data, created_at) \
             VALUES ($1, $2, $3::jsonb, $4) RETURNING version",
        )
        .bind(user_id)
        .bind(algorithm)
        .bind(auth_data.to_string())
        .bind(unix_now())
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn backup_version(
        &self,
        user_id: i64,
        version: Option<i64>,
    ) -> Result<BackupVersion> {
        let row = sqlx::query(VERSION)
            .bind(user_id)
            .bind(version)
            .fetch_one(&self.db)
            .await?;
        Ok(BackupVersion {
            version: row.try_get("version")?,
            algorithm: row.try_get("algorithm")?,
            auth_data: json_column(&row, "auth_data")?,
            etag: row.try_get("etag")?,
            count: row.try_get("count")?,
        })
    }

    pub async fn update_backup_auth_data(
        &self,
        user_id: i64,
        version: i64,
        auth_data: &Value,
    ) -> Result<()> {
        let changed = sqlx::query(
            "UPDATE chat_key_backup_versions SET auth_data = $3::jsonb \
             WHERE version = $1 AND user_id = $2",
        )
        .bind(version)
        .bind(user_id)
        .bind(auth_data.to_string())
        .execute(&self.db)
        .await?;
        if changed.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    pub async fn delete_backup_version(&self, user_id: i64, version: i64) -> Result<()> {
        let removed =
            sqlx::query("DELETE FROM chat_key_backup_versions WHERE version = $1 AND user_id = $2")
                .bind(version)
                .bind(user_id)
                .execute(&self.db)
                .await?;
        if removed.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    pub async fn put_backup_keys(
        &self,
        user_id: i64,
        version: i64,
        keys: &[BackupKey],
    ) -> Result<BackupStatus> {
        let mut tx = self.db.begin().await?;
        own_version(&mut tx, user_id, version).await?;
        for key in keys {
            sqlx::query(
                "INSERT INTO chat_key_backup_keys (version, room_id, session_id, first_message_index, \
                 forwarded_count, is_verified, session_data) VALUES ($1, $2, $3, $4, $5, $6, $7::jsonb) \
                 ON CONFLICT (version, room_id, session_id) DO UPDATE SET \
                 first_message_index = excluded.first_message_index, \
                 forwarded_count = excluded.forwarded_count, is_verified = excluded.is_verified, \
                 session_data = excluded.session_data \
                 WHERE (excluded.is_verified AND NOT chat_key_backup_keys.is_verified) \
                 OR (excluded.is_verified = chat_key_backup_keys.is_verified AND \
                     (excluded.first_message_index < chat_key_backup_keys.first_message_index \
                      OR (excluded.first_message_index = chat_key_backup_keys.first_message_index \
                          AND excluded.forwarded_count < chat_key_backup_keys.forwarded_count)))",
            )
            .bind(version)
            .bind(&key.room_id)
            .bind(&key.session_id)
            .bind(key.first_message_index)
            .bind(key.forwarded_count)
            .bind(key.is_verified)
            .bind(key.session_data.to_string())
            .execute(&mut *tx)
            .await?;
        }
        let found = status(&mut tx, version).await?;
        tx.commit().await?;
        Ok(found)
    }

    pub async fn backup_keys(
        &self,
        user_id: i64,
        version: i64,
        room_id: Option<&str>,
        session_id: Option<&str>,
    ) -> Result<Vec<BackupKey>> {
        let rows = sqlx::query(
            "SELECT k.room_id, k.session_id, k.first_message_index, k.forwarded_count, k.is_verified, \
             k.session_data::text AS session_data FROM chat_key_backup_keys k \
             JOIN chat_key_backup_versions v ON v.version = k.version \
             WHERE v.user_id = $1 AND k.version = $2 AND ($3::text IS NULL OR k.room_id = $3) \
             AND ($4::text IS NULL OR k.session_id = $4) ORDER BY k.room_id, k.session_id",
        )
        .bind(user_id)
        .bind(version)
        .bind(room_id)
        .bind(session_id)
        .fetch_all(&self.db)
        .await?;
        rows.iter()
            .map(|row| {
                Ok(BackupKey {
                    room_id: row.try_get("room_id")?,
                    session_id: row.try_get("session_id")?,
                    first_message_index: row.try_get("first_message_index")?,
                    forwarded_count: row.try_get("forwarded_count")?,
                    is_verified: row.try_get("is_verified")?,
                    session_data: json_column(row, "session_data")?,
                })
            })
            .collect::<sqlx::Result<_>>()
            .map_err(Error::from)
    }

    pub async fn delete_backup_keys(
        &self,
        user_id: i64,
        version: i64,
        room_id: Option<&str>,
        session_id: Option<&str>,
    ) -> Result<BackupStatus> {
        let mut tx = self.db.begin().await?;
        own_version(&mut tx, user_id, version).await?;
        sqlx::query(
            "DELETE FROM chat_key_backup_keys WHERE version = $1 \
             AND ($2::text IS NULL OR room_id = $2) AND ($3::text IS NULL OR session_id = $3)",
        )
        .bind(version)
        .bind(room_id)
        .bind(session_id)
        .execute(&mut *tx)
        .await?;
        let found = status(&mut tx, version).await?;
        tx.commit().await?;
        Ok(found)
    }
}
