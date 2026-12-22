use serde_json::Value;
use sqlx::{FromRow, Row};

use super::Chat;
use super::json_column;
use crate::secret::unix_now;
use crate::{Error, Result};

const KEY_TYPES: [&str; 3] = ["master", "self_signing", "user_signing"];

#[derive(Clone, Debug, PartialEq, Eq, FromRow)]
pub struct KeySignature {
    pub target_user_id: i64,
    pub target_key_id: String,
    pub signer_user_id: i64,
    pub signer_key_id: String,
    pub signature: String,
}

impl Chat {
    pub async fn upload_cross_signing_keys(
        &self,
        user_id: i64,
        keys: &[(String, Value)],
    ) -> Result<()> {
        if keys
            .iter()
            .any(|(key_type, _)| !KEY_TYPES.contains(&key_type.as_str()))
        {
            return Err(Error::invalid("key_type", "unknown cross-signing key type"));
        }
        let mut tx = self.db.begin().await?;
        for (key_type, key) in keys {
            sqlx::query(
                "INSERT INTO chat_cross_signing_keys (user_id, key_type, key, updated_at) \
                 VALUES ($1, $2, $3::jsonb, $4) \
                 ON CONFLICT (user_id, key_type) DO UPDATE SET key = excluded.key, \
                 updated_at = excluded.updated_at",
            )
            .bind(user_id)
            .bind(key_type)
            .bind(key.to_string())
            .bind(unix_now())
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn cross_signing_keys(&self, user_id: i64) -> Result<Vec<(String, Value)>> {
        let rows = sqlx::query(
            "SELECT key_type, key::text AS key FROM chat_cross_signing_keys \
             WHERE user_id = $1 ORDER BY key_type",
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await?;
        rows.iter()
            .map(|row| Ok((row.try_get("key_type")?, json_column(row, "key")?)))
            .collect::<sqlx::Result<_>>()
            .map_err(Error::from)
    }

    pub async fn upload_signatures(
        &self,
        uploader_id: i64,
        signatures: &[KeySignature],
    ) -> Result<()> {
        if signatures
            .iter()
            .any(|found| found.signer_user_id != uploader_id)
        {
            return Err(Error::Forbidden);
        }
        let mut tx = self.db.begin().await?;
        for found in signatures {
            sqlx::query(
                "INSERT INTO chat_key_signatures \
                 (target_user_id, target_key_id, signer_user_id, signer_key_id, signature) \
                 VALUES ($1, $2, $3, $4, $5) \
                 ON CONFLICT (target_user_id, target_key_id, signer_user_id, signer_key_id) \
                 DO UPDATE SET signature = excluded.signature",
            )
            .bind(found.target_user_id)
            .bind(&found.target_key_id)
            .bind(found.signer_user_id)
            .bind(&found.signer_key_id)
            .bind(&found.signature)
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn signatures_for(&self, target_user_id: i64) -> Result<Vec<KeySignature>> {
        Ok(sqlx::query_as(
            "SELECT target_user_id, target_key_id, signer_user_id, signer_key_id, signature \
             FROM chat_key_signatures WHERE target_user_id = $1 \
             ORDER BY target_key_id, signer_user_id, signer_key_id",
        )
        .bind(target_user_id)
        .fetch_all(&self.db)
        .await?)
    }
}
