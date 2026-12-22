use super::Mail;
use crate::Result;
use crate::secret::unix_now;

pub const BACKOFF_AFTER_FAILURES: i32 = 3;
const BASE_SECONDS: i64 = 300;
const CAP_SECONDS: i64 = 6 * 3600;

#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct DestinationState {
    pub failures: i32,
    pub next_attempt_at: i64,
}

pub fn destination_delay(failures: i32) -> i64 {
    if failures < BACKOFF_AFTER_FAILURES {
        return 0;
    }
    let doublings = u32::try_from((failures - BACKOFF_AFTER_FAILURES).min(16)).unwrap_or(0);
    BASE_SECONDS
        .saturating_mul(1_i64 << doublings)
        .min(CAP_SECONDS)
}

impl Mail {
    pub async fn destination_state(&self, domain: &str) -> Result<Option<DestinationState>> {
        Ok(sqlx::query_as(
            "SELECT failures, next_attempt_at FROM mail_destinations WHERE domain = $1",
        )
        .bind(domain)
        .fetch_optional(&self.db)
        .await?)
    }

    pub async fn destination_wait(&self, domain: &str) -> Result<i64> {
        let state = self.destination_state(domain).await?;
        Ok(state.map_or(0, |state| (state.next_attempt_at - unix_now()).max(0)))
    }

    pub async fn destination_failed(&self, domain: &str) -> Result<DestinationState> {
        let now = unix_now();
        let mut tx = self.db.begin().await?;
        let failures: i32 = sqlx::query_scalar(
            "INSERT INTO mail_destinations (domain, failures, next_attempt_at, updated_at) \
             VALUES ($1, 1, 0, $2) \
             ON CONFLICT (domain) DO UPDATE SET failures = mail_destinations.failures + 1, updated_at = $2 \
             RETURNING failures",
        )
        .bind(domain)
        .bind(now)
        .fetch_one(&mut *tx)
        .await?;
        let next_attempt_at = now + destination_delay(failures);
        sqlx::query("UPDATE mail_destinations SET next_attempt_at = $2 WHERE domain = $1")
            .bind(domain)
            .bind(next_attempt_at)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(DestinationState {
            failures,
            next_attempt_at,
        })
    }

    pub async fn destination_ok(&self, domain: &str) -> Result<()> {
        sqlx::query("DELETE FROM mail_destinations WHERE domain = $1")
            .bind(domain)
            .execute(&self.db)
            .await?;
        Ok(())
    }
}
