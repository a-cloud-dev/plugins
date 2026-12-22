use super::{
    ADMITTED_SECONDS, Admission, AdmissionStatus, Calls, MAX_NAME_CHARS, MAX_PENDING_PER_ROOM,
    PENDING_SECONDS, Room,
};
use crate::iam::Resource;
use crate::iam::catalogue::GUEST_ADMIT;
use crate::secret::unix_now;
use crate::{Error, Result};

#[derive(sqlx::FromRow)]
struct Row {
    id: i64,
    room_id: i64,
    name: String,
    status: String,
    created_at: i64,
    expires_at: i64,
}

impl Row {
    fn into_admission(self, now: i64) -> Admission {
        let status = match self.status.as_str() {
            "denied" => AdmissionStatus::Denied,
            _ if self.expires_at <= now => AdmissionStatus::Expired,
            "admitted" => AdmissionStatus::Admitted,
            _ => AdmissionStatus::Pending,
        };
        Admission {
            id: self.id,
            room_id: self.room_id,
            name: self.name,
            status,
            created_at: self.created_at,
            expires_at: self.expires_at,
        }
    }
}

const COLUMNS: &str = "id, room_id, name, status, created_at, expires_at";

fn clean_name(name: &str) -> Result<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty()
        || name.chars().count() > MAX_NAME_CHARS
        || name.chars().any(char::is_control)
    {
        return Err(Error::invalid("name", "use 1 to 60 characters"));
    }
    Ok(name)
}

impl Calls {
    pub async fn request_admission(&self, room: &Room, name: &str) -> Result<Admission> {
        let name = clean_name(name)?;
        let now = unix_now();
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM call_admissions \
             WHERE room_id = $1 AND status = 'pending' AND expires_at > $2",
        )
        .bind(room.id)
        .bind(now)
        .fetch_one(&self.db)
        .await?;
        if waiting >= MAX_PENDING_PER_ROOM {
            return Err(Error::Throttled);
        }
        let (status, seconds) = if room.lobby {
            ("pending", PENDING_SECONDS)
        } else {
            ("admitted", ADMITTED_SECONDS)
        };
        let row: Row = sqlx::query_as(&format!(
            "INSERT INTO call_admissions (room_id, name, status, created_at, decided_at, expires_at) \
             VALUES ($1, $2, $3, $4, CASE WHEN $3 = 'admitted' THEN $4 END, $5) RETURNING {COLUMNS}"
        ))
        .bind(room.id)
        .bind(&name)
        .bind(status)
        .bind(now)
        .bind(now + seconds)
        .fetch_one(&self.db)
        .await?;
        Ok(row.into_admission(now))
    }

    pub async fn admission(&self, room_id: i64, id: i64) -> Result<Admission> {
        let row: Row = sqlx::query_as(&format!(
            "SELECT {COLUMNS} FROM call_admissions WHERE id = $1 AND room_id = $2"
        ))
        .bind(id)
        .bind(room_id)
        .fetch_one(&self.db)
        .await?;
        Ok(row.into_admission(unix_now()))
    }

    pub async fn pending(&self, owner_id: i64, room_id: i64) -> Result<Vec<Admission>> {
        let now = unix_now();
        let rows: Vec<Row> = sqlx::query_as(
            "SELECT a.id, a.room_id, a.name, a.status, a.created_at, a.expires_at \
             FROM call_admissions a JOIN call_rooms r ON r.id = a.room_id \
             WHERE r.id = $1 AND r.owner_id = $2 AND a.status = 'pending' AND a.expires_at > $3 \
             ORDER BY a.created_at, a.id",
        )
        .bind(room_id)
        .bind(owner_id)
        .bind(now)
        .fetch_all(&self.db)
        .await?;
        Ok(rows
            .into_iter()
            .map(|row| row.into_admission(now))
            .collect())
    }

    pub async fn decide(
        &self,
        owner_id: i64,
        room_id: i64,
        id: i64,
        admit: bool,
    ) -> Result<Admission> {
        self.iam
            .require(owner_id, GUEST_ADMIT, Resource::call(room_id))
            .await?;
        let now = unix_now();
        let (status, expires) = if admit {
            ("admitted", now + ADMITTED_SECONDS)
        } else {
            ("denied", now + PENDING_SECONDS)
        };
        let row: Option<Row> = sqlx::query_as(&format!(
            "UPDATE call_admissions SET status = $4, decided_at = $5, expires_at = $6 \
             WHERE id = $1 AND room_id = $2 AND status = 'pending' AND expires_at > $5 \
               AND EXISTS (SELECT 1 FROM call_rooms WHERE id = $2 AND owner_id = $3) \
             RETURNING {COLUMNS}"
        ))
        .bind(id)
        .bind(room_id)
        .bind(owner_id)
        .bind(status)
        .bind(now)
        .bind(expires)
        .fetch_optional(&self.db)
        .await?;
        match row {
            Some(row) => Ok(row.into_admission(now)),
            None => Err(Error::NotFound),
        }
    }

    pub async fn sweep_admissions(&self) -> Result<u64> {
        Ok(
            sqlx::query("DELETE FROM call_admissions WHERE expires_at < $1")
                .bind(unix_now() - ADMITTED_SECONDS)
                .execute(&self.db)
                .await?
                .rows_affected(),
        )
    }
}

impl Calls {
    pub async fn expire_pending(&self) -> Result<u64> {
        Ok(
            sqlx::query("DELETE FROM call_admissions WHERE status = 'pending' AND expires_at < $1")
                .bind(unix_now())
                .execute(&self.db)
                .await?
                .rows_affected(),
        )
    }
}
