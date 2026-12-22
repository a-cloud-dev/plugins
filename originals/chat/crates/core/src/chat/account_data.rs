use serde_json::Value;
use sqlx::PgConnection;
use sqlx::Row;

use super::Chat;
use super::append::next_position;
use super::json_column;
use super::notice::{Notice, publish};
use crate::{Error, Result};

#[derive(Clone, Debug, PartialEq)]
pub struct AccountData {
    pub room_id: Option<String>,
    pub data_type: String,
    pub content: Value,
    pub stream_pos: i64,
}

fn from_row(row: &sqlx::postgres::PgRow) -> sqlx::Result<AccountData> {
    let room_id: String = row.try_get("room_id")?;
    Ok(AccountData {
        room_id: (!room_id.is_empty()).then_some(room_id),
        data_type: row.try_get("data_type")?,
        content: json_column(row, "content")?,
        stream_pos: row.try_get("stream_pos")?,
    })
}

pub(crate) async fn write_account_data(
    conn: &mut PgConnection,
    user_id: i64,
    room_id: &str,
    data_type: &str,
    content: &Value,
) -> Result<i64> {
    let stream_pos = next_position(conn, "ephemeral", 1).await?;
    sqlx::query(
        "INSERT INTO chat_account_data (user_id, room_id, data_type, content, stream_pos) \
         VALUES ($1, $2, $3, $4::jsonb, $5) \
         ON CONFLICT (user_id, room_id, data_type) DO UPDATE SET \
         content = excluded.content, stream_pos = excluded.stream_pos",
    )
    .bind(user_id)
    .bind(room_id)
    .bind(data_type)
    .bind(content.to_string())
    .bind(stream_pos)
    .execute(&mut *conn)
    .await?;
    publish(conn, &Notice::AccountData { user_id }).await?;
    Ok(stream_pos)
}

impl Chat {
    pub async fn set_account_data(
        &self,
        user_id: i64,
        room_id: Option<&str>,
        data_type: &str,
        content: &Value,
    ) -> Result<i64> {
        if data_type.is_empty() || data_type.len() > 255 {
            return Err(Error::invalid("type", "use 1 to 255 characters"));
        }
        let mut tx = self.db.begin().await?;
        if let Some(room) = room_id {
            let known: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM chat_memberships WHERE room_id = $1 AND user_id = $2)",
            )
            .bind(room)
            .bind(user_id)
            .fetch_one(&mut *tx)
            .await?;
            if !known {
                return Err(Error::Forbidden);
            }
        }
        let stream_pos =
            write_account_data(&mut tx, user_id, room_id.unwrap_or(""), data_type, content).await?;
        tx.commit().await?;
        Ok(stream_pos)
    }

    pub async fn account_data(
        &self,
        user_id: i64,
        room_id: Option<&str>,
        data_type: &str,
    ) -> Result<Option<Value>> {
        let row = sqlx::query(
            "SELECT room_id, data_type, content::text AS content, stream_pos FROM chat_account_data \
             WHERE user_id = $1 AND room_id = $2 AND data_type = $3",
        )
        .bind(user_id)
        .bind(room_id.unwrap_or(""))
        .bind(data_type)
        .fetch_optional(&self.db)
        .await?;
        Ok(row
            .as_ref()
            .map(from_row)
            .transpose()?
            .map(|found| found.content))
    }

    pub async fn account_data_since(&self, user_id: i64, since: i64) -> Result<Vec<AccountData>> {
        let rows = sqlx::query(
            "SELECT room_id, data_type, content::text AS content, stream_pos FROM chat_account_data \
             WHERE user_id = $1 AND stream_pos > $2 ORDER BY stream_pos",
        )
        .bind(user_id)
        .bind(since)
        .fetch_all(&self.db)
        .await?;
        Ok(rows.iter().map(from_row).collect::<sqlx::Result<_>>()?)
    }
}
