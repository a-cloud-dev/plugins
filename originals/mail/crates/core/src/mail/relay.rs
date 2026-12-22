use serde::{Deserialize, Serialize};

use super::Mail;
use crate::Result;

const KEY: &str = "mail.relay";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RelaySettings {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password_sealed: Option<String>,
}

impl Mail {
    pub async fn relay_settings(&self) -> Result<Option<RelaySettings>> {
        let stored: Option<String> =
            sqlx::query_scalar("SELECT value FROM settings WHERE key = $1")
                .bind(KEY)
                .fetch_optional(&self.db)
                .await?;
        Ok(stored.and_then(|text| serde_json::from_str(&text).ok()))
    }

    pub async fn set_relay_settings(&self, relay: &RelaySettings) -> Result<()> {
        let text = serde_json::to_string(relay)
            .map_err(|error| crate::Error::invalid("relay", error.to_string()))?;
        sqlx::query(
            "INSERT INTO settings (key, value) VALUES ($1, $2) \
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
        )
        .bind(KEY)
        .bind(text)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn clear_relay_settings(&self) -> Result<()> {
        sqlx::query("DELETE FROM settings WHERE key = $1")
            .bind(KEY)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
