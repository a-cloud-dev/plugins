use sqlx::{PgConnection, Row};

use super::Editing;
use crate::secret::unix_now;
use crate::{Error, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Lock {
    Acquired { expires_at: i64 },
    Held { by: String, expires_at: i64 },
}

pub(super) async fn owner(
    conn: &mut PgConnection,
    file_id: i64,
    now: i64,
) -> Result<Option<String>> {
    let row =
        sqlx::query("SELECT connection FROM editing_locks WHERE file_id = $1 AND expires_at > $2")
            .bind(file_id)
            .bind(now)
            .fetch_optional(&mut *conn)
            .await?;
    Ok(row.map(|r| r.get("connection")))
}

pub(super) async fn extend(
    conn: &mut PgConnection,
    file_id: i64,
    connection: &str,
    until: i64,
) -> Result<()> {
    sqlx::query("UPDATE editing_locks SET expires_at = $3 WHERE file_id = $1 AND connection = $2")
        .bind(file_id)
        .bind(connection)
        .bind(until)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

pub(super) async fn guard(
    conn: &mut PgConnection,
    file_id: i64,
    connection: &str,
    now: i64,
    seconds: i64,
) -> Result<()> {
    match owner(conn, file_id, now).await? {
        Some(held) if held != connection => Err(Error::Locked),
        Some(_) => extend(conn, file_id, connection, now + seconds).await,
        None => Ok(()),
    }
}

pub(super) async fn drop_connection(
    conn: &mut PgConnection,
    file_id: i64,
    connection: &str,
) -> Result<()> {
    sqlx::query("DELETE FROM editing_locks WHERE file_id = $1 AND connection = $2")
        .bind(file_id)
        .bind(connection)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

impl Editing {
    pub async fn acquire_lock(&self, user_id: i64, file_id: i64, connection: &str) -> Result<Lock> {
        let access = self.require_edit(user_id, file_id).await?;
        if connection.is_empty() || connection.len() > 64 {
            return Err(Error::invalid("connection", "invalid"));
        }
        self.sync(file_id, &access.entry.node.etag).await?;
        let now = unix_now();
        let until = now + self.limits.lock_seconds;
        let taken = sqlx::query(
            "INSERT INTO editing_locks (file_id, connection, user_id, expires_at) VALUES ($1, $2, $3, $4)
             ON CONFLICT (file_id) DO UPDATE
                SET connection = EXCLUDED.connection, user_id = EXCLUDED.user_id, expires_at = EXCLUDED.expires_at
                WHERE editing_locks.expires_at <= $5 OR editing_locks.connection = EXCLUDED.connection
             RETURNING expires_at",
        )
        .bind(file_id)
        .bind(connection)
        .bind(user_id)
        .bind(until)
        .bind(now)
        .fetch_optional(&self.db)
        .await?;
        if let Some(row) = taken {
            return Ok(Lock::Acquired {
                expires_at: row.get("expires_at"),
            });
        }
        let row =
            sqlx::query("SELECT connection, expires_at FROM editing_locks WHERE file_id = $1")
                .bind(file_id)
                .fetch_one(&self.db)
                .await?;
        Ok(Lock::Held {
            by: row.get("connection"),
            expires_at: row.get("expires_at"),
        })
    }

    pub async fn release_lock(&self, user_id: i64, file_id: i64, connection: &str) -> Result<()> {
        self.require_edit(user_id, file_id).await?;
        let mut conn = self.db.acquire().await?;
        drop_connection(&mut conn, file_id, connection).await
    }
}
