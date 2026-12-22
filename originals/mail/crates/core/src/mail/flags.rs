use sqlx::PgPool;

use super::Mail;
use super::lock::{lock_one, next_modseq};
use super::notify::notify;
use crate::{Error, Result};

const MAX_KEYWORDS: usize = 64;
const MAX_KEYWORD_BYTES: usize = 64;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Flags {
    pub seen: bool,
    pub answered: bool,
    pub flagged: bool,
    pub deleted: bool,
    pub draft: bool,
    pub keywords: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FlagOp {
    Replace(Flags),
    Add(Flags),
    Remove(Flags),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Updated {
    pub uid: i64,
    pub modseq: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreOutcome {
    pub highestmodseq: i64,
    pub updated: Vec<Updated>,
    pub modified: Vec<i64>,
}

impl Flags {
    pub fn seen() -> Self {
        Self {
            seen: true,
            ..Self::default()
        }
    }

    pub(crate) fn normalized(&self) -> Result<Self> {
        if self.keywords.len() > MAX_KEYWORDS {
            return Err(Error::invalid("keywords", "too many keywords"));
        }
        let mut keywords = Vec::with_capacity(self.keywords.len());
        for keyword in &self.keywords {
            let is_atom = !keyword.is_empty()
                && keyword.len() <= MAX_KEYWORD_BYTES
                && keyword.bytes().all(|b| {
                    b.is_ascii_graphic()
                        && !matches!(b, b'(' | b')' | b'{' | b'%' | b'*' | b'"' | b'\\' | b']')
                });
            if !is_atom {
                return Err(Error::invalid("keywords", "a keyword is not an IMAP atom"));
            }
            keywords.push(keyword.to_ascii_lowercase());
        }
        keywords.sort_unstable();
        keywords.dedup();
        Ok(Self {
            keywords,
            ..self.clone()
        })
    }
}

const STORE: &str = "WITH target AS ( \
       SELECT uid, \
         CASE $3::int WHEN 0 THEN $4 WHEN 1 THEN is_seen OR $4 ELSE is_seen AND NOT $4 END AS n_seen, \
         CASE $3::int WHEN 0 THEN $5 WHEN 1 THEN is_answered OR $5 ELSE is_answered AND NOT $5 END AS n_answered, \
         CASE $3::int WHEN 0 THEN $6 WHEN 1 THEN is_flagged OR $6 ELSE is_flagged AND NOT $6 END AS n_flagged, \
         CASE $3::int WHEN 0 THEN $7 WHEN 1 THEN is_deleted OR $7 ELSE is_deleted AND NOT $7 END AS n_deleted, \
         CASE $3::int WHEN 0 THEN $8 WHEN 1 THEN is_draft OR $8 ELSE is_draft AND NOT $8 END AS n_draft, \
         CASE $3::int WHEN 0 THEN $9::text[] \
           WHEN 1 THEN ARRAY(SELECT DISTINCT k FROM unnest(keywords || $9::text[]) k ORDER BY k) \
           ELSE ARRAY(SELECT k FROM unnest(keywords) k WHERE k <> ALL($9::text[]) ORDER BY k) END AS n_keywords, \
         is_seen, is_answered, is_flagged, is_deleted, is_draft, keywords \
       FROM mail_mailbox_messages \
       WHERE mailbox_id = $1 AND uid = ANY($2) AND ($10::bigint IS NULL OR modseq <= $10)), \
     changed AS (SELECT * FROM target WHERE (n_seen, n_answered, n_flagged, n_deleted, n_draft, n_keywords) \
         IS DISTINCT FROM (is_seen, is_answered, is_flagged, is_deleted, is_draft, keywords)) \
     UPDATE mail_mailbox_messages x SET is_seen = c.n_seen, is_answered = c.n_answered, \
         is_flagged = c.n_flagged, is_deleted = c.n_deleted, is_draft = c.n_draft, \
         keywords = c.n_keywords, modseq = $11 \
     FROM changed c WHERE x.mailbox_id = $1 AND x.uid = c.uid RETURNING x.uid";

async fn failed_check(
    db: &mut sqlx::PgConnection,
    mailbox_id: i64,
    uids: &[i64],
    unchanged_since: i64,
) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar(
        "SELECT uid FROM mail_mailbox_messages WHERE mailbox_id = $1 AND uid = ANY($2) AND modseq > $3 ORDER BY uid",
    )
    .bind(mailbox_id)
    .bind(uids)
    .bind(unchanged_since)
    .fetch_all(db)
    .await?)
}

impl Mail {
    pub async fn store_flags(
        &self,
        user_id: i64,
        mailbox_id: i64,
        uids: &[i64],
        op: &FlagOp,
        unchanged_since: Option<i64>,
    ) -> Result<StoreOutcome> {
        store(&self.db, user_id, mailbox_id, uids, op, unchanged_since).await
    }
}

async fn store(
    db: &PgPool,
    user_id: i64,
    mailbox_id: i64,
    uids: &[i64],
    op: &FlagOp,
    unchanged_since: Option<i64>,
) -> Result<StoreOutcome> {
    let (mode, flags) = match op {
        FlagOp::Replace(flags) => (0_i32, flags),
        FlagOp::Add(flags) => (1, flags),
        FlagOp::Remove(flags) => (2, flags),
    };
    let flags = flags.normalized()?;
    let mut tx = db.begin().await?;
    let locked = lock_one(&mut tx, user_id, mailbox_id).await?;
    let modified = match unchanged_since {
        Some(since) => failed_check(&mut tx, mailbox_id, uids, since).await?,
        None => Vec::new(),
    };
    let modseq = locked.highestmodseq + 1;
    let changed: Vec<i64> = sqlx::query_scalar(STORE)
        .bind(mailbox_id)
        .bind(uids)
        .bind(mode)
        .bind(flags.seen)
        .bind(flags.answered)
        .bind(flags.flagged)
        .bind(flags.deleted)
        .bind(flags.draft)
        .bind(&flags.keywords)
        .bind(unchanged_since)
        .bind(modseq)
        .fetch_all(&mut *tx)
        .await?;
    let highestmodseq = if changed.is_empty() {
        locked.highestmodseq
    } else {
        let bumped = next_modseq(&mut tx, mailbox_id).await?;
        notify(&mut tx, user_id, mailbox_id, bumped).await?;
        bumped
    };
    tx.commit().await?;
    let mut updated: Vec<Updated> = changed
        .into_iter()
        .map(|uid| Updated { uid, modseq })
        .collect();
    updated.sort_unstable_by_key(|entry| entry.uid);
    Ok(StoreOutcome {
        highestmodseq,
        updated,
        modified,
    })
}
