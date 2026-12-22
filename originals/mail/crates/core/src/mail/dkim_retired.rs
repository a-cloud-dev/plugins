use super::Mail;
use crate::secret::unix_now;
use crate::{Error, Result};

pub const DKIM_OVERLAP_SECONDS: i64 = 7 * 86_400;

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct RetiredDkim {
    pub domain_id: i64,
    pub selector: String,
    pub public_key: String,
    pub retired_at: i64,
    pub delete_after: i64,
}

impl Mail {
    pub async fn retire_dkim(
        &self,
        domain_id: i64,
        selector: &str,
        public_key: &str,
    ) -> Result<()> {
        if selector.is_empty() || public_key.is_empty() || public_key.len() > 4096 {
            return Err(Error::invalid("dkim", "the retired key is not usable"));
        }
        let now = unix_now();
        sqlx::query(
            "INSERT INTO mail_dkim_retired (domain_id, selector, public_key, retired_at, delete_after) \
             VALUES ($1, $2, $3, $4, $5) \
             ON CONFLICT (domain_id, selector) DO UPDATE SET delete_after = EXCLUDED.delete_after",
        )
        .bind(domain_id)
        .bind(selector)
        .bind(public_key)
        .bind(now)
        .bind(now + DKIM_OVERLAP_SECONDS)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn retired_dkim(&self, domain_id: i64) -> Result<Vec<RetiredDkim>> {
        Ok(sqlx::query_as(
            "SELECT domain_id, selector, public_key, retired_at, delete_after FROM mail_dkim_retired \
             WHERE domain_id = $1 AND delete_after > $2 ORDER BY retired_at",
        )
        .bind(domain_id)
        .bind(unix_now())
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn purge_retired_dkim(&self) -> Result<u64> {
        let done = sqlx::query("DELETE FROM mail_dkim_retired WHERE delete_after <= $1")
            .bind(unix_now())
            .execute(&self.db)
            .await?;
        Ok(done.rows_affected())
    }
}
