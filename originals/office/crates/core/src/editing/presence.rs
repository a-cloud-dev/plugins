use serde_json::Value;
use sqlx::Row;
use sqlx::postgres::PgRow;

use super::{Editing, Role, hub};
use crate::secret::unix_now;
use crate::{Error, Result};

const PALETTE: [&str; 12] = [
    "#d9480f", "#1c7ed6", "#2f9e44", "#ae3ec9", "#e8590c", "#0b7285", "#c2255c", "#5f3dc4",
    "#66a80f", "#e03131", "#1864ab", "#f08c00",
];

pub fn color_of(file_id: i64, user_id: i64) -> &'static str {
    let mixed = (file_id as u64)
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add((user_id as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F));
    let index = (mixed >> 32) as usize % PALETTE.len();
    PALETTE[index]
}

#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub user_id: i64,
    pub connection: String,
    pub name: String,
    pub color: String,
    pub avatar: Option<String>,
    pub role: Role,
    pub focus: Option<Value>,
    pub rev: i64,
    pub joined_at: i64,
}

impl Member {
    fn from_row(row: &PgRow) -> Result<Self> {
        let can_edit: bool = row.try_get("can_edit")?;
        Ok(Self {
            user_id: row.try_get("user_id")?,
            connection: row.try_get("connection")?,
            name: row.try_get("name")?,
            color: row.try_get("color")?,
            avatar: row.try_get("avatar")?,
            role: if can_edit { Role::Edit } else { Role::View },
            focus: row.try_get("focus")?,
            rev: row.try_get("rev")?,
            joined_at: row.try_get("joined_at")?,
        })
    }
}

impl Editing {
    pub async fn join(
        &self,
        user_id: i64,
        file_id: i64,
        connection: &str,
        role: Role,
    ) -> Result<Member> {
        if connection.is_empty() || connection.len() > 64 {
            return Err(Error::invalid("connection", "invalid"));
        }
        let now = unix_now();
        let live: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM editing_presence WHERE file_id = $1 AND seen_at >= $2 AND connection <> $3",
        )
        .bind(file_id)
        .bind(now - self.limits.presence_expiry_seconds)
        .bind(connection)
        .fetch_one(&self.db)
        .await?;
        if live >= self.limits.max_participants {
            return Err(Error::Throttled);
        }
        let mut tx = self.db.begin().await?;
        let row = sqlx::query(
            "INSERT INTO editing_presence
                 (file_id, connection, user_id, name, color, avatar, can_edit, joined_at, seen_at)
             SELECT $1, $2, u.id, u.display_name, $4, '/avatar/' || u.username || '/64', $5, $6, $6
             FROM users u WHERE u.id = $3
             ON CONFLICT (file_id, connection) DO UPDATE
                 SET seen_at = $6, can_edit = $5, rev = nextval('editing_presence_rev')
                 WHERE editing_presence.user_id = $3
             RETURNING user_id, connection, name, color, avatar, can_edit, focus, rev, joined_at",
        )
        .bind(file_id)
        .bind(connection)
        .bind(user_id)
        .bind(color_of(file_id, user_id))
        .bind(role.can_edit())
        .bind(now)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(Error::Forbidden)?;
        hub::notify(&mut tx, &format!("p:{file_id}")).await?;
        tx.commit().await?;
        Member::from_row(&row)
    }

    pub async fn heartbeat(&self, file_id: i64, connection: &str, role: Role) -> Result<()> {
        sqlx::query(
            "UPDATE editing_presence SET seen_at = $3, can_edit = $4 WHERE file_id = $1 AND connection = $2",
        )
        .bind(file_id)
        .bind(connection)
        .bind(unix_now())
        .bind(role.can_edit())
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn set_focus(
        &self,
        user_id: i64,
        file_id: i64,
        connection: &str,
        focus: Option<&Value>,
    ) -> Result<()> {
        self.access(user_id, file_id).await?;
        self.charge_presence(user_id, file_id)?;
        if let Some(focus) = focus {
            let size = serde_json::to_vec(focus).map_or(usize::MAX, |bytes| bytes.len());
            if size > self.limits.max_focus_bytes {
                return Err(Error::invalid("focus", "too_large"));
            }
        }
        let mut tx = self.db.begin().await?;
        let changed = sqlx::query(
            "UPDATE editing_presence SET focus = $4, seen_at = $5, rev = nextval('editing_presence_rev')
             WHERE file_id = $1 AND connection = $2 AND user_id = $3",
        )
        .bind(file_id)
        .bind(connection)
        .bind(user_id)
        .bind(focus)
        .bind(unix_now())
        .execute(&mut *tx)
        .await?
        .rows_affected();
        if changed == 0 {
            return Err(Error::NotFound);
        }
        hub::notify(&mut tx, &format!("p:{file_id}")).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn leave(&self, file_id: i64, connection: &str) -> Result<()> {
        let mut tx = self.db.begin().await?;
        sqlx::query("DELETE FROM editing_presence WHERE file_id = $1 AND connection = $2")
            .bind(file_id)
            .bind(connection)
            .execute(&mut *tx)
            .await?;
        super::locks::drop_connection(&mut tx, file_id, connection).await?;
        hub::notify(&mut tx, &format!("p:{file_id}")).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn roster(&self, file_id: i64) -> Result<Vec<Member>> {
        let rows = sqlx::query(
            "SELECT user_id, connection, name, color, avatar, can_edit, focus, rev, joined_at
             FROM editing_presence WHERE file_id = $1 AND seen_at >= $2
             ORDER BY joined_at, connection",
        )
        .bind(file_id)
        .bind(unix_now() - self.limits.presence_expiry_seconds)
        .fetch_all(&self.db)
        .await?;
        rows.iter().map(Member::from_row).collect()
    }
}
