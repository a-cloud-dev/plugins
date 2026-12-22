use sqlx::FromRow;

use super::Chat;
use crate::secret::{digest, random_token, unix_now};
use crate::{Error, Result};

const TOKEN_LENGTH: usize = 64;
const DEVICE_ID_LENGTH: usize = 10;
const MAX_NAME_LENGTH: usize = 120;
const SEEN_GRANULARITY: i64 = 60;
const MAX_DEVICES_PER_USER: i64 = 200;

#[derive(Clone, Debug, PartialEq, Eq, FromRow)]
pub struct Device {
    pub user_id: i64,
    pub device_id: String,
    pub display_name: String,
    pub created_at: i64,
    pub last_seen_at: i64,
    pub last_seen_ip: String,
}

#[derive(Clone, Debug, PartialEq, Eq, FromRow)]
pub struct DeviceAuth {
    pub user_id: i64,
    pub device_id: String,
}

#[derive(Clone, Debug)]
pub struct NewDevice<'a> {
    pub user_id: i64,
    pub device_id: Option<&'a str>,
    pub display_name: &'a str,
    pub ip: &'a str,
}

const COLUMNS: &str = "user_id, device_id, display_name, created_at, last_seen_at, last_seen_ip";

fn clip(text: &str) -> String {
    text.chars().take(MAX_NAME_LENGTH).collect()
}

impl Chat {
    pub async fn create_device(&self, new: &NewDevice<'_>) -> Result<(Device, String)> {
        let token = format!("acm_{}", random_token(TOKEN_LENGTH));
        let device_id = new
            .device_id
            .map_or_else(|| random_token(DEVICE_ID_LENGTH).to_uppercase(), clip);
        let now = unix_now();
        let mut tx = self.db.begin().await?;
        let active: Option<i64> = sqlx::query_scalar(
            "SELECT id FROM users WHERE id = $1 AND NOT is_disabled AND NOT is_team FOR SHARE",
        )
        .bind(new.user_id)
        .fetch_optional(&mut *tx)
        .await?;
        if active.is_none() {
            return Err(Error::Unauthorized);
        }
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM chat_devices WHERE user_id = $1")
            .bind(new.user_id)
            .fetch_one(&mut *tx)
            .await?;
        if count >= MAX_DEVICES_PER_USER {
            return Err(Error::Throttled);
        }
        let device = sqlx::query_as(&format!(
            "INSERT INTO chat_devices (user_id, device_id, display_name, token_hash, created_at, \
             last_seen_at, last_seen_ip) VALUES ($1, $2, $3, $4, $5, $5, $6) \
             ON CONFLICT (user_id, device_id) DO UPDATE SET token_hash = excluded.token_hash, \
             display_name = excluded.display_name, last_seen_at = excluded.last_seen_at, \
             last_seen_ip = excluded.last_seen_ip \
             RETURNING {COLUMNS}"
        ))
        .bind(new.user_id)
        .bind(&device_id)
        .bind(clip(new.display_name))
        .bind(digest(&token).as_slice())
        .bind(now)
        .bind(clip(new.ip))
        .fetch_one(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok((device, token))
    }

    pub async fn authenticate_device(&self, token: &str) -> Result<Option<DeviceAuth>> {
        let now = unix_now();
        Ok(sqlx::query_as(
            "WITH hit AS ( \
               SELECT d.user_id, d.device_id, d.last_seen_at FROM chat_devices d \
               JOIN users u ON u.id = d.user_id WHERE d.token_hash = $1 AND NOT u.is_disabled), \
             touched AS ( \
               UPDATE chat_devices d SET last_seen_at = $2 FROM hit \
               WHERE d.user_id = hit.user_id AND d.device_id = hit.device_id AND hit.last_seen_at < $3) \
             SELECT user_id, device_id FROM hit",
        )
        .bind(digest(token).as_slice())
        .bind(now)
        .bind(now - SEEN_GRANULARITY)
        .fetch_optional(&self.db)
        .await?)
    }

    pub async fn devices(&self, user_id: i64) -> Result<Vec<Device>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {COLUMNS} FROM chat_devices WHERE user_id = $1 ORDER BY last_seen_at DESC, device_id"
        ))
        .bind(user_id)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn device(&self, user_id: i64, device_id: &str) -> Result<Device> {
        Ok(sqlx::query_as(&format!(
            "SELECT {COLUMNS} FROM chat_devices WHERE user_id = $1 AND device_id = $2"
        ))
        .bind(user_id)
        .bind(device_id)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn rename_device(&self, user_id: i64, device_id: &str, name: &str) -> Result<()> {
        let changed = sqlx::query(
            "UPDATE chat_devices SET display_name = $3 WHERE user_id = $1 AND device_id = $2",
        )
        .bind(user_id)
        .bind(device_id)
        .bind(clip(name))
        .execute(&self.db)
        .await?;
        if changed.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    pub async fn delete_device(&self, user_id: i64, device_id: &str) -> Result<()> {
        let removed = sqlx::query("DELETE FROM chat_devices WHERE user_id = $1 AND device_id = $2")
            .bind(user_id)
            .bind(device_id)
            .execute(&self.db)
            .await?;
        if removed.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    pub async fn kill_devices(&self, user_id: i64, keep_device: Option<&str>) -> Result<u64> {
        let removed = sqlx::query(
            "DELETE FROM chat_devices WHERE user_id = $1 AND ($2::text IS NULL OR device_id <> $2)",
        )
        .bind(user_id)
        .bind(keep_device)
        .execute(&self.db)
        .await?;
        Ok(removed.rows_affected())
    }
}
