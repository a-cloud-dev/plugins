use super::super::service::Calendars;
use crate::secret::{random_token, unix_now};
use crate::{Error, Result};

const INSERT: &str = include_str!("../../../sql/schedule/inbox_insert.sql");
const LIST: &str = include_str!("../../../sql/schedule/inbox_list.sql");
const FIND: &str = include_str!("../../../sql/schedule/inbox_find.sql");
const DELETE: &str = include_str!("../../../sql/schedule/inbox_delete.sql");
const TRIM: &str = include_str!("../../../sql/schedule/inbox_trim.sql");
const EXPIRE: &str = include_str!("../../../sql/schedule/inbox_expire.sql");
const KEEP_PER_PERSON: i64 = 200;
const KEEP_SECONDS: i64 = 30 * 24 * 3600;

#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Message {
    pub id: i64,
    pub uri: String,
    pub method: String,
    pub uid: String,
    pub data: String,
    pub created_at: i64,
}

pub fn itip(method: &str, event_text: &str) -> String {
    let mut out = String::new();
    for line in event_text.lines() {
        if line.to_ascii_uppercase().starts_with("METHOD:") {
            continue;
        }
        out.push_str(line);
        out.push_str("\r\n");
        if line.eq_ignore_ascii_case("BEGIN:VCALENDAR") {
            out.push_str(&format!("METHOD:{method}\r\n"));
        }
    }
    out
}

impl Calendars {
    pub(super) async fn store_message(
        &self,
        user: i64,
        method: &str,
        uid: &str,
        data: &str,
    ) -> Result<()> {
        let uri = format!("{}-{}.ics", unix_now(), random_token(10).to_lowercase());
        sqlx::query(INSERT)
            .bind(user)
            .bind(uri)
            .bind(method)
            .bind(uid)
            .bind(data)
            .bind(unix_now())
            .execute(self.collections.pool())
            .await?;
        sqlx::query(TRIM)
            .bind(user)
            .bind(KEEP_PER_PERSON)
            .execute(self.collections.pool())
            .await?;
        Ok(())
    }

    pub async fn inbox(&self, user: i64) -> Result<Vec<Message>> {
        Ok(sqlx::query_as(LIST)
            .bind(user)
            .bind(KEEP_PER_PERSON)
            .fetch_all(self.collections.pool())
            .await?)
    }

    pub async fn inbox_message(&self, user: i64, uri: &str) -> Result<Message> {
        let found: Option<Message> = sqlx::query_as(FIND)
            .bind(user)
            .bind(uri)
            .fetch_optional(self.collections.pool())
            .await?;
        found.ok_or(Error::NotFound)
    }

    pub async fn delete_inbox_message(&self, user: i64, uri: &str) -> Result<()> {
        let removed = sqlx::query(DELETE)
            .bind(user)
            .bind(uri)
            .execute(self.collections.pool())
            .await?;
        if removed.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }

    pub async fn prune_inbox(&self) -> Result<u64> {
        let removed = sqlx::query(EXPIRE)
            .bind(unix_now() - KEEP_SECONDS)
            .execute(self.collections.pool())
            .await?;
        Ok(removed.rows_affected())
    }
}
