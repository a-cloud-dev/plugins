use serde_json::Value;
use sqlx::Row;

use super::Chat;
use super::append::next_position;
use super::json_column;
use super::notice::{Notice, publish};
use crate::{Error, Result};

const MAX_DELIVERIES: usize = 1000;
const MAX_MESSAGE_BYTES: usize = 64 * 1024;
const MAX_QUEUE_PER_DEVICE: i64 = 10_000;

#[derive(Clone, Debug)]
pub struct ToDeviceDelivery {
    pub user_id: i64,
    pub device_id: Option<String>,
    pub content: Value,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ToDeviceMessage {
    pub stream_id: i64,
    pub sender: String,
    pub event_type: String,
    pub content: Value,
}

impl Chat {
    async fn expand_targets(
        &self,
        deliveries: &[ToDeviceDelivery],
    ) -> Result<(Vec<i64>, Vec<String>, Vec<String>)> {
        let mut users = Vec::new();
        let mut devices = Vec::new();
        let mut contents = Vec::new();
        for delivery in deliveries {
            let content = delivery.content.to_string();
            if content.len() > MAX_MESSAGE_BYTES {
                return Err(Error::invalid(
                    "messages",
                    "a message is larger than 64 KiB",
                ));
            }
            let targets: Vec<String> = match &delivery.device_id {
                Some(device) => vec![device.clone()],
                None => {
                    sqlx::query_scalar("SELECT device_id FROM chat_devices WHERE user_id = $1")
                        .bind(delivery.user_id)
                        .fetch_all(&self.db)
                        .await?
                }
            };
            for device in targets {
                users.push(delivery.user_id);
                devices.push(device);
                contents.push(content.clone());
            }
        }
        Ok((users, devices, contents))
    }

    pub async fn send_to_device(
        &self,
        sender: &str,
        event_type: &str,
        deliveries: &[ToDeviceDelivery],
    ) -> Result<u64> {
        if deliveries.len() > MAX_DELIVERIES {
            return Err(Error::invalid(
                "messages",
                "too many recipients in one request",
            ));
        }
        let (users, devices, contents) = self.expand_targets(deliveries).await?;
        if users.is_empty() {
            return Ok(0);
        }
        let mut tx = self.db.begin().await?;
        let count = i64::try_from(users.len()).unwrap_or(i64::MAX);
        let last = next_position(&mut tx, "to_device", count).await?;
        let ids: Vec<i64> = (0..count).map(|offset| last - count + 1 + offset).collect();
        let stored = sqlx::query(
            "INSERT INTO chat_to_device (stream_id, user_id, device_id, sender, event_type, content) \
             SELECT t.stream_id, t.user_id, t.device_id, $1, $2, t.content::jsonb \
             FROM unnest($3::bigint[], $4::bigint[], $5::text[], $6::text[]) \
               AS t(stream_id, user_id, device_id, content) \
             JOIN chat_devices d ON d.user_id = t.user_id AND d.device_id = t.device_id \
             WHERE (SELECT count(*) FROM chat_to_device q \
                    WHERE q.user_id = t.user_id AND q.device_id = t.device_id) < $7",
        )
        .bind(sender)
        .bind(event_type)
        .bind(&ids)
        .bind(&users)
        .bind(&devices)
        .bind(&contents)
        .bind(MAX_QUEUE_PER_DEVICE)
        .execute(&mut *tx)
        .await?;
        let mut notified = users.clone();
        notified.sort_unstable();
        notified.dedup();
        for user_id in notified {
            publish(&mut tx, &Notice::ToDevice { user_id }).await?;
        }
        tx.commit().await?;
        Ok(stored.rows_affected())
    }

    pub async fn to_device_since(
        &self,
        user_id: i64,
        device_id: &str,
        since: i64,
        limit: i64,
    ) -> Result<Vec<ToDeviceMessage>> {
        let rows = sqlx::query(
            "SELECT stream_id, sender, event_type, content::text AS content FROM chat_to_device \
             WHERE user_id = $1 AND device_id = $2 AND stream_id > $3 ORDER BY stream_id LIMIT $4",
        )
        .bind(user_id)
        .bind(device_id)
        .bind(since)
        .bind(limit.clamp(1, 1000))
        .fetch_all(&self.db)
        .await?;
        rows.iter()
            .map(|row| {
                Ok(ToDeviceMessage {
                    stream_id: row.try_get("stream_id")?,
                    sender: row.try_get("sender")?,
                    event_type: row.try_get("event_type")?,
                    content: json_column(row, "content")?,
                })
            })
            .collect::<sqlx::Result<_>>()
            .map_err(Error::from)
    }

    pub async fn ack_to_device(&self, user_id: i64, device_id: &str, through: i64) -> Result<u64> {
        let removed = sqlx::query(
            "DELETE FROM chat_to_device WHERE user_id = $1 AND device_id = $2 AND stream_id <= $3",
        )
        .bind(user_id)
        .bind(device_id)
        .bind(through)
        .execute(&self.db)
        .await?;
        Ok(removed.rows_affected())
    }

    pub async fn max_to_device_pos(&self) -> Result<i64> {
        Ok(sqlx::query_scalar(
            "SELECT COALESCE((SELECT pos FROM chat_streams WHERE name = 'to_device'), 0)",
        )
        .fetch_one(&self.db)
        .await?)
    }
}
