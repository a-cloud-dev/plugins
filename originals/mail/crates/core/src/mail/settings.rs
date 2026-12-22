use super::Mail;
use crate::Result;

const MAX_SIGNATURE_CHARS: usize = 4000;

impl Mail {
    pub async fn signature(&self, user_id: i64) -> Result<String> {
        let found: Option<String> =
            sqlx::query_scalar("SELECT signature FROM mail_settings WHERE user_id = $1")
                .bind(user_id)
                .fetch_optional(&self.db)
                .await?;
        Ok(found.unwrap_or_default())
    }

    pub async fn set_signature(&self, user_id: i64, signature: &str) -> Result<()> {
        let cleaned: String = signature
            .replace("\r\n", "\n")
            .chars()
            .filter(|c| !c.is_control() || *c == '\n')
            .take(MAX_SIGNATURE_CHARS)
            .collect();
        sqlx::query(
            "INSERT INTO mail_settings (user_id, signature) VALUES ($1, $2) \
             ON CONFLICT (user_id) DO UPDATE SET signature = EXCLUDED.signature",
        )
        .bind(user_id)
        .bind(cleaned.trim_end())
        .execute(&self.db)
        .await?;
        Ok(())
    }

    pub async fn labels(&self, user_id: i64) -> Result<Vec<String>> {
        Ok(sqlx::query_scalar(
            "SELECT DISTINCT k FROM mail_mailbox_messages x JOIN mail_mailboxes b ON b.id = x.mailbox_id, \
             unnest(x.keywords) k WHERE b.user_id = $1 ORDER BY k LIMIT 200",
        )
        .bind(user_id)
        .fetch_all(&self.db)
        .await?)
    }
}
