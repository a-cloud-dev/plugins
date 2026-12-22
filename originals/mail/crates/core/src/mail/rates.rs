use super::Mail;
use crate::Result;
use crate::secret::unix_now;

const KEEP_SECONDS: i64 = 86_400;

impl Mail {
    pub async fn rate_count(&self, key: &str, window: i64) -> Result<i64> {
        let count: Option<i64> =
            sqlx::query_scalar("SELECT count FROM mail_rates WHERE key = $1 AND window_start > $2")
                .bind(key)
                .bind(unix_now() - window)
                .fetch_optional(&self.db)
                .await?;
        Ok(count.unwrap_or(0))
    }

    pub async fn rate_add(&self, key: &str, amount: i64, window: i64) -> Result<i64> {
        let now = unix_now();
        let count: i64 = sqlx::query_scalar(
            "INSERT INTO mail_rates (key, window_start, count) VALUES ($1, $2, $3) \
             ON CONFLICT (key) DO UPDATE SET \
               window_start = CASE WHEN mail_rates.window_start <= $2 - $4 THEN $2 ELSE mail_rates.window_start END, \
               count = CASE WHEN mail_rates.window_start <= $2 - $4 THEN $3 ELSE mail_rates.count + $3 END \
             RETURNING count",
        )
        .bind(key)
        .bind(now)
        .bind(amount)
        .bind(window)
        .fetch_one(&self.db)
        .await?;
        if rand::random::<u8>() < 4 {
            sqlx::query("DELETE FROM mail_rates WHERE window_start < $1")
                .bind(now - KEEP_SECONDS.max(window))
                .execute(&self.db)
                .await?;
        }
        Ok(count)
    }
}
