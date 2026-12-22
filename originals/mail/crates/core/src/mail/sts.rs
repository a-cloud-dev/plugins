use super::Mail;
use crate::secret::unix_now;
use crate::{Error, Result};

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct StsPolicy {
    pub domain: String,
    pub policy_id: String,
    pub mode: String,
    pub mx: Vec<String>,
    pub max_age: i64,
    pub fetched_at: i64,
}

impl StsPolicy {
    pub fn is_fresh(&self) -> bool {
        self.fetched_at + self.max_age > unix_now()
    }
}

impl Mail {
    pub async fn sts_policy(&self, domain: &str) -> Result<Option<StsPolicy>> {
        Ok(sqlx::query_as(
            "SELECT domain, policy_id, mode, mx, max_age, fetched_at FROM mail_sts_policies WHERE domain = $1",
        )
        .bind(domain)
        .fetch_optional(&self.db)
        .await?)
    }

    pub async fn store_sts_policy(&self, policy: &StsPolicy) -> Result<()> {
        if !matches!(policy.mode.as_str(), "enforce" | "testing" | "none")
            || policy.mx.len() > 100
            || policy.max_age < 0
        {
            return Err(Error::invalid("policy", "the policy is not usable"));
        }
        sqlx::query(
            "INSERT INTO mail_sts_policies (domain, policy_id, mode, mx, max_age, fetched_at) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (domain) DO UPDATE SET policy_id = EXCLUDED.policy_id, mode = EXCLUDED.mode, \
               mx = EXCLUDED.mx, max_age = EXCLUDED.max_age, fetched_at = EXCLUDED.fetched_at",
        )
        .bind(&policy.domain)
        .bind(&policy.policy_id)
        .bind(&policy.mode)
        .bind(&policy.mx)
        .bind(policy.max_age)
        .bind(policy.fetched_at)
        .execute(&self.db)
        .await?;
        Ok(())
    }
}
