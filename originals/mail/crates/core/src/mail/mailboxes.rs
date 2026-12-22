use rand::Rng;
use sqlx::PgConnection;

use super::Mail;
use crate::secret::unix_now;
use crate::{Error, Result};

const MAX_COMPONENT_CHARS: usize = 128;
const MAX_NAME_BYTES: usize = 1024;
const MAX_DEPTH: usize = 10;
const MAX_MAILBOXES: i64 = 5000;
const DELIMITER: char = '/';

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Inbox,
    Drafts,
    Sent,
    Junk,
    Trash,
    Archive,
}

impl Role {
    pub const ALL: [Self; 6] = [
        Self::Inbox,
        Self::Drafts,
        Self::Sent,
        Self::Junk,
        Self::Trash,
        Self::Archive,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Inbox => "inbox",
            Self::Drafts => "drafts",
            Self::Sent => "sent",
            Self::Junk => "junk",
            Self::Trash => "trash",
            Self::Archive => "archive",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Inbox => "INBOX",
            Self::Drafts => "Drafts",
            Self::Sent => "Sent",
            Self::Junk => "Junk",
            Self::Trash => "Trash",
            Self::Archive => "Archive",
        }
    }

    pub const fn special_use(self) -> Option<&'static str> {
        match self {
            Self::Inbox => None,
            Self::Drafts => Some("\\Drafts"),
            Self::Sent => Some("\\Sent"),
            Self::Junk => Some("\\Junk"),
            Self::Trash => Some("\\Trash"),
            Self::Archive => Some("\\Archive"),
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.as_str() == text)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct Mailbox {
    pub id: i64,
    pub user_id: i64,
    pub name: String,
    pub role: Option<String>,
    pub uidvalidity: i64,
    pub uidnext: i64,
    pub highestmodseq: i64,
    pub is_subscribed: bool,
    pub created_at: i64,
}

impl Mailbox {
    pub fn role(&self) -> Option<Role> {
        self.role.as_deref().and_then(Role::parse)
    }
}

pub(crate) fn normalize_name(input: &str) -> Result<String> {
    let invalid = |reason: &str| Error::invalid("mailbox", reason);
    if input.len() > MAX_NAME_BYTES {
        return Err(invalid("the name is too long"));
    }
    let mut parts: Vec<&str> = input.split(DELIMITER).collect();
    if parts.len() > MAX_DEPTH {
        return Err(invalid("the hierarchy is too deep"));
    }
    for part in &parts {
        let is_bad = part.is_empty()
            || part.chars().count() > MAX_COMPONENT_CHARS
            || part
                .chars()
                .any(|c| c.is_control() || matches!(c, '*' | '%' | '\u{2028}' | '\u{2029}'))
            || part.trim() != *part
            || matches!(*part, "." | "..");
        if is_bad {
            return Err(invalid("a name part is empty or uses forbidden characters"));
        }
    }
    if parts[0].eq_ignore_ascii_case(Role::Inbox.name()) {
        parts[0] = Role::Inbox.name();
    }
    Ok(parts.join("/"))
}

fn parents_of(name: &str) -> Vec<String> {
    let mut parents = Vec::new();
    let mut end = 0;
    for part in name.split(DELIMITER) {
        end += part.len();
        if end < name.len() {
            parents.push(name[..end].to_owned());
        }
        end += 1;
    }
    parents
}

pub(crate) fn fresh_uidvalidity() -> i64 {
    i64::from(rand::rng().random_range(1..=u32::MAX))
}

pub(crate) async fn ensure_special(conn: &mut PgConnection, user_id: i64) -> Result<()> {
    let names: Vec<&str> = Role::ALL.iter().map(|role| role.name()).collect();
    let roles: Vec<&str> = Role::ALL.iter().map(|role| role.as_str()).collect();
    let validities: Vec<i64> = Role::ALL.iter().map(|_| fresh_uidvalidity()).collect();
    sqlx::query(
        "INSERT INTO mail_mailboxes (user_id, name, role, uidvalidity, created_at) \
         SELECT $1, n, r, v, $5 FROM unnest($2::text[], $3::text[], $4::bigint[]) AS t(n, r, v) \
         ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(&names)
    .bind(&roles)
    .bind(&validities)
    .bind(unix_now())
    .execute(conn)
    .await?;
    Ok(())
}

async fn insert(conn: &mut PgConnection, user_id: i64, name: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO mail_mailboxes (user_id, name, uidvalidity, created_at) VALUES ($1, $2, $3, $4) \
         ON CONFLICT DO NOTHING",
    )
    .bind(user_id)
    .bind(name)
    .bind(fresh_uidvalidity())
    .bind(unix_now())
    .execute(conn)
    .await?;
    Ok(())
}

impl Mail {
    pub async fn ensure_special_mailboxes(&self, user_id: i64) -> Result<Vec<Mailbox>> {
        self.mailboxes(user_id).await
    }

    pub async fn mailboxes(&self, user_id: i64) -> Result<Vec<Mailbox>> {
        let existing: Vec<Mailbox> =
            sqlx::query_as("SELECT * FROM mail_mailboxes WHERE user_id = $1 ORDER BY name")
                .bind(user_id)
                .fetch_all(&self.db)
                .await?;
        if existing.iter().filter(|m| m.role.is_some()).count() >= Role::ALL.len() {
            return Ok(existing);
        }
        let mut conn = self.db.acquire().await?;
        ensure_special(&mut conn, user_id).await?;
        Ok(
            sqlx::query_as("SELECT * FROM mail_mailboxes WHERE user_id = $1 ORDER BY name")
                .bind(user_id)
                .fetch_all(&mut *conn)
                .await?,
        )
    }

    async fn find_or_ensure(&self, sql: &str, user_id: i64, value: &str) -> Result<Mailbox> {
        if let Some(found) = sqlx::query_as::<_, Mailbox>(sql)
            .bind(user_id)
            .bind(value)
            .fetch_optional(&self.db)
            .await?
        {
            return Ok(found);
        }
        let mut conn = self.db.acquire().await?;
        ensure_special(&mut conn, user_id).await?;
        Ok(sqlx::query_as(sql)
            .bind(user_id)
            .bind(value)
            .fetch_one(&mut *conn)
            .await?)
    }

    pub async fn mailbox_by_role(&self, user_id: i64, role: Role) -> Result<Mailbox> {
        self.find_or_ensure(
            "SELECT * FROM mail_mailboxes WHERE user_id = $1 AND role = $2",
            user_id,
            role.as_str(),
        )
        .await
    }

    pub async fn mailbox(&self, user_id: i64, id: i64) -> Result<Mailbox> {
        Ok(
            sqlx::query_as("SELECT * FROM mail_mailboxes WHERE user_id = $1 AND id = $2")
                .bind(user_id)
                .bind(id)
                .fetch_one(&self.db)
                .await?,
        )
    }

    pub async fn mailbox_named(&self, user_id: i64, name: &str) -> Result<Mailbox> {
        let name = normalize_name(name)?;
        self.find_or_ensure(
            "SELECT * FROM mail_mailboxes WHERE user_id = $1 AND name = $2",
            user_id,
            &name,
        )
        .await
    }

    pub async fn create_mailbox(&self, user_id: i64, name: &str) -> Result<Mailbox> {
        let name = normalize_name(name)?;
        let mut tx = self.db.begin().await?;
        super::lock::user_turn(&mut tx, user_id).await?;
        ensure_special(&mut tx, user_id).await?;
        let count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM mail_mailboxes WHERE user_id = $1")
                .bind(user_id)
                .fetch_one(&mut *tx)
                .await?;
        if count >= MAX_MAILBOXES {
            return Err(Error::QuotaExceeded);
        }
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM mail_mailboxes WHERE user_id = $1 AND name = $2)",
        )
        .bind(user_id)
        .bind(&name)
        .fetch_one(&mut *tx)
        .await?;
        if exists {
            return Err(Error::AlreadyExists(name));
        }
        for parent in parents_of(&name) {
            insert(&mut tx, user_id, &parent).await?;
        }
        insert(&mut tx, user_id, &name).await?;
        let created =
            sqlx::query_as("SELECT * FROM mail_mailboxes WHERE user_id = $1 AND name = $2")
                .bind(user_id)
                .bind(&name)
                .fetch_one(&mut *tx)
                .await?;
        tx.commit().await?;
        Ok(created)
    }

    pub async fn rename_mailbox(&self, user_id: i64, id: i64, new_name: &str) -> Result<Mailbox> {
        let new_name = normalize_name(new_name)?;
        let mut tx = self.db.begin().await?;
        super::lock::user_turn(&mut tx, user_id).await?;
        let current: Mailbox = sqlx::query_as(
            "SELECT * FROM mail_mailboxes WHERE user_id = $1 AND id = $2 FOR UPDATE",
        )
        .bind(user_id)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        if current.role.is_some() {
            return Err(Error::invalid(
                "mailbox",
                "special mailboxes cannot be renamed",
            ));
        }
        let inside_itself = new_name.starts_with(&format!("{}{DELIMITER}", current.name));
        if inside_itself || new_name == current.name {
            return Err(Error::invalid("mailbox", "choose another name"));
        }
        let taken: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM mail_mailboxes WHERE user_id = $1 AND name = $2)",
        )
        .bind(user_id)
        .bind(&new_name)
        .fetch_one(&mut *tx)
        .await?;
        if taken {
            return Err(Error::AlreadyExists(new_name));
        }
        for parent in parents_of(&new_name) {
            insert(&mut tx, user_id, &parent).await?;
        }
        sqlx::query(
            "UPDATE mail_mailboxes SET name = $3 || substr(name, char_length($2) + 1) \
             WHERE user_id = $1 AND (name = $2 OR name LIKE $4 ESCAPE '\\')",
        )
        .bind(user_id)
        .bind(&current.name)
        .bind(&new_name)
        .bind(format!("{}/%", escape_like(&current.name)))
        .execute(&mut *tx)
        .await?;
        let renamed = sqlx::query_as("SELECT * FROM mail_mailboxes WHERE id = $1")
            .bind(id)
            .fetch_one(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(renamed)
    }

    pub async fn delete_mailbox(&self, user_id: i64, id: i64) -> Result<()> {
        let mut tx = self.db.begin().await?;
        super::lock::user_turn(&mut tx, user_id).await?;
        let current: Mailbox = sqlx::query_as(
            "SELECT * FROM mail_mailboxes WHERE user_id = $1 AND id = $2 FOR UPDATE",
        )
        .bind(user_id)
        .bind(id)
        .fetch_one(&mut *tx)
        .await?;
        if current.role.is_some() {
            return Err(Error::invalid(
                "mailbox",
                "special mailboxes cannot be deleted",
            ));
        }
        let has_children: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM mail_mailboxes WHERE user_id = $1 AND name LIKE $2 ESCAPE '\\')",
        )
        .bind(user_id)
        .bind(format!("{}/%", escape_like(&current.name)))
        .fetch_one(&mut *tx)
        .await?;
        if has_children {
            return Err(Error::invalid(
                "mailbox",
                "delete the child mailboxes first",
            ));
        }
        let held: Vec<i64> = sqlx::query_scalar(
            "SELECT DISTINCT message_id FROM mail_mailbox_messages WHERE mailbox_id = $1",
        )
        .bind(id)
        .fetch_all(&mut *tx)
        .await?;
        sqlx::query("DELETE FROM mail_mailboxes WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await?;
        super::expunge::collect_orphans(&mut tx, &held).await?;
        tx.commit().await?;
        Ok(())
    }

    pub async fn set_subscribed(&self, user_id: i64, id: i64, is_subscribed: bool) -> Result<()> {
        let done = sqlx::query(
            "UPDATE mail_mailboxes SET is_subscribed = $3 WHERE user_id = $1 AND id = $2",
        )
        .bind(user_id)
        .bind(id)
        .bind(is_subscribed)
        .execute(&self.db)
        .await?;
        if done.rows_affected() == 0 {
            return Err(Error::NotFound);
        }
        Ok(())
    }
}

fn escape_like(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}
