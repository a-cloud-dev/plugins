use super::Mail;
use super::address::{check_domain, parse_address};
use crate::secret::unix_now;
use crate::{Error, Result};

const CATCH_ALL: &str = "*";
const MAX_SEALED_KEY: usize = 16_384;
const MAX_SELECTOR: usize = 63;

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct Domain {
    pub id: i64,
    pub name: String,
    pub is_enabled: bool,
    pub dkim_selector: Option<String>,
    pub dkim_key_sealed: Option<String>,
    pub created_at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddressKind {
    Primary,
    Alias,
}

impl AddressKind {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Primary => "primary",
            Self::Alias => "alias",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct MailAddress {
    pub id: i64,
    pub domain_id: i64,
    pub local_part: String,
    pub domain: String,
    pub user_id: i64,
    pub kind: String,
    pub is_catch_all: bool,
}

const ADDRESS_COLUMNS: &str =
    "a.id, a.domain_id, a.local_part, d.name AS domain, a.user_id, a.kind, a.is_catch_all";

const RESOLVE: &str = "SELECT u.id FROM users u WHERE u.id = ( \
       SELECT a.user_id FROM mail_addresses a JOIN mail_domains d ON d.id = a.domain_id \
       WHERE d.name = $1 AND d.is_enabled AND a.local_part = ANY($2) \
       ORDER BY a.is_catch_all, array_position($2, a.local_part) LIMIT 1) \
     AND NOT u.is_disabled AND u.deleted_at IS NULL";

impl Mail {
    pub async fn add_domain(&self, name: &str) -> Result<Domain> {
        let name = name.to_ascii_lowercase();
        check_domain(&name)?;
        sqlx::query_as("INSERT INTO mail_domains (name, created_at) VALUES ($1, $2) RETURNING *")
            .bind(&name)
            .bind(unix_now())
            .fetch_one(&self.db)
            .await
            .map_err(|error| Error::from(error).or_exists(&name))
    }

    pub async fn domains(&self) -> Result<Vec<Domain>> {
        Ok(sqlx::query_as("SELECT * FROM mail_domains ORDER BY name")
            .fetch_all(&self.db)
            .await?)
    }

    pub async fn serves_domain(&self, name: &str) -> Result<bool> {
        Ok(sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM mail_domains WHERE name = lower($1) AND is_enabled)",
        )
        .bind(name)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn domain(&self, id: i64) -> Result<Domain> {
        Ok(sqlx::query_as("SELECT * FROM mail_domains WHERE id = $1")
            .bind(id)
            .fetch_one(&self.db)
            .await?)
    }

    pub async fn set_domain_enabled(&self, id: i64, is_enabled: bool) -> Result<()> {
        let done = sqlx::query("UPDATE mail_domains SET is_enabled = $2 WHERE id = $1")
            .bind(id)
            .bind(is_enabled)
            .execute(&self.db)
            .await?;
        found(done.rows_affected())
    }

    pub async fn set_dkim(&self, id: i64, selector: &str, sealed_key: &str) -> Result<()> {
        let is_selector = !selector.is_empty()
            && selector.len() <= MAX_SELECTOR
            && selector
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
        if !is_selector {
            return Err(Error::invalid("selector", "use letters, digits, - and _"));
        }
        if sealed_key.is_empty() || sealed_key.len() > MAX_SEALED_KEY {
            return Err(Error::invalid("dkimKey", "the sealed key has a wrong size"));
        }
        let done = sqlx::query(
            "UPDATE mail_domains SET dkim_selector = $2, dkim_key_sealed = $3 WHERE id = $1",
        )
        .bind(id)
        .bind(selector)
        .bind(sealed_key)
        .execute(&self.db)
        .await?;
        found(done.rows_affected())
    }

    pub async fn clear_dkim(&self, id: i64) -> Result<()> {
        let done = sqlx::query(
            "UPDATE mail_domains SET dkim_selector = NULL, dkim_key_sealed = NULL WHERE id = $1",
        )
        .bind(id)
        .execute(&self.db)
        .await?;
        found(done.rows_affected())
    }

    pub async fn remove_domain(&self, id: i64) -> Result<()> {
        let done = sqlx::query("DELETE FROM mail_domains WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        found(done.rows_affected())
    }

    pub async fn add_address(
        &self,
        domain_id: i64,
        local_part: &str,
        user_id: i64,
        kind: AddressKind,
    ) -> Result<MailAddress> {
        let domain = self.domain(domain_id).await?;
        let parsed = parse_address(&format!("{local_part}@{}", domain.name))?;
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO mail_addresses (domain_id, local_part, user_id, kind, created_at) \
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
        )
        .bind(domain_id)
        .bind(&parsed.local)
        .bind(user_id)
        .bind(kind.as_str())
        .bind(unix_now())
        .fetch_one(&self.db)
        .await
        .map_err(|error| Error::from(error).or_exists(&parsed.canonical()))?;
        self.address(id).await
    }

    pub async fn address(&self, id: i64) -> Result<MailAddress> {
        Ok(sqlx::query_as(&format!(
            "SELECT {ADDRESS_COLUMNS} FROM mail_addresses a JOIN mail_domains d ON d.id = a.domain_id WHERE a.id = $1"
        ))
        .bind(id)
        .fetch_one(&self.db)
        .await?)
    }

    pub async fn addresses_of(&self, user_id: i64) -> Result<Vec<MailAddress>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {ADDRESS_COLUMNS} FROM mail_addresses a JOIN mail_domains d ON d.id = a.domain_id \
             WHERE a.user_id = $1 ORDER BY a.kind, d.name, a.local_part"
        ))
        .bind(user_id)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn addresses(&self, user_id: Option<i64>) -> Result<Vec<MailAddress>> {
        Ok(sqlx::query_as(&format!(
            "SELECT {ADDRESS_COLUMNS} FROM mail_addresses a JOIN mail_domains d ON d.id = a.domain_id \
             WHERE ($1::bigint IS NULL OR a.user_id = $1) AND NOT a.is_catch_all \
             ORDER BY d.name, a.local_part"
        ))
        .bind(user_id)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn remove_address(&self, id: i64) -> Result<()> {
        let done = sqlx::query("DELETE FROM mail_addresses WHERE id = $1")
            .bind(id)
            .execute(&self.db)
            .await?;
        found(done.rows_affected())
    }

    pub async fn set_catch_all(&self, domain_id: i64, user_id: Option<i64>) -> Result<()> {
        let mut tx = self.db.begin().await?;
        sqlx::query("DELETE FROM mail_addresses WHERE domain_id = $1 AND is_catch_all")
            .bind(domain_id)
            .execute(&mut *tx)
            .await?;
        if let Some(user_id) = user_id {
            sqlx::query(
                "INSERT INTO mail_addresses (domain_id, local_part, user_id, kind, is_catch_all, created_at) \
                 VALUES ($1, $2, $3, 'alias', TRUE, $4)",
            )
            .bind(domain_id)
            .bind(CATCH_ALL)
            .bind(user_id)
            .bind(unix_now())
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok(())
    }

    pub async fn resolve_recipient(&self, address: &str) -> Result<Option<i64>> {
        let parsed = parse_address(address)?;
        Ok(sqlx::query_scalar(RESOLVE)
            .bind(&parsed.domain)
            .bind(lookup_keys(&parsed.local))
            .fetch_optional(&self.db)
            .await?)
    }
}

fn lookup_keys(local: &str) -> Vec<String> {
    let mut keys = vec![local.to_owned()];
    if let Some((base, tag)) = local.split_once('+')
        && !base.is_empty()
        && !tag.is_empty()
    {
        keys.push(base.to_owned());
    }
    keys.push(CATCH_ALL.to_owned());
    keys
}

fn found(rows: u64) -> Result<()> {
    if rows == 0 {
        Err(Error::NotFound)
    } else {
        Ok(())
    }
}
