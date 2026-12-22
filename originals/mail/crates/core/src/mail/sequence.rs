use super::Mail;
use super::messages::{COLUMNS, FROM, MailboxMessage};
use crate::{Error, Result};

const MAX_RANGES: usize = 10_000;
const MAX_UIDS: usize = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UidRange {
    pub start: i64,
    pub end: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeqRange {
    pub start: i64,
    pub end: Option<i64>,
}

impl UidRange {
    pub const fn one(uid: i64) -> Self {
        Self {
            start: uid,
            end: Some(uid),
        }
    }

    pub const fn from(start: i64) -> Self {
        Self { start, end: None }
    }
}

fn bounds(ranges: &[(i64, Option<i64>)]) -> Result<(Vec<i64>, Vec<i64>)> {
    if ranges.len() > MAX_RANGES {
        return Err(Error::invalid("set", "too many ranges"));
    }
    let mut starts = Vec::with_capacity(ranges.len());
    let mut ends = Vec::with_capacity(ranges.len());
    for (start, end) in ranges {
        let end = end.unwrap_or(i64::MAX);
        starts.push(*start.min(&end));
        ends.push(*start.max(&end));
    }
    Ok((starts, ends))
}

impl Mail {
    pub(crate) async fn require_mailbox(&self, user_id: i64, mailbox_id: i64) -> Result<()> {
        let owned: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM mail_mailboxes WHERE id = $1 AND user_id = $2)",
        )
        .bind(mailbox_id)
        .bind(user_id)
        .fetch_one(&self.db)
        .await?;
        if owned { Ok(()) } else { Err(Error::NotFound) }
    }

    pub async fn fetch(
        &self,
        user_id: i64,
        mailbox_id: i64,
        uids: &[i64],
    ) -> Result<Vec<MailboxMessage>> {
        if uids.len() > MAX_UIDS {
            return Err(Error::invalid("uids", "too many uids"));
        }
        self.require_mailbox(user_id, mailbox_id).await?;
        Ok(sqlx::query_as(&format!(
            "SELECT {COLUMNS} {FROM} WHERE x.mailbox_id = $1 AND x.uid = ANY($2) ORDER BY x.uid"
        ))
        .bind(mailbox_id)
        .bind(uids)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn fetch_uid_ranges(
        &self,
        user_id: i64,
        mailbox_id: i64,
        ranges: &[UidRange],
    ) -> Result<Vec<MailboxMessage>> {
        let pairs: Vec<_> = ranges.iter().map(|r| (r.start, r.end)).collect();
        let (starts, ends) = bounds(&pairs)?;
        self.require_mailbox(user_id, mailbox_id).await?;
        Ok(sqlx::query_as(&format!(
            "SELECT {COLUMNS} {FROM} WHERE x.mailbox_id = $1 AND EXISTS \
             (SELECT 1 FROM unnest($2::bigint[], $3::bigint[]) r(s, e) WHERE x.uid BETWEEN r.s AND r.e) \
             ORDER BY x.uid LIMIT {MAX_UIDS}"
        ))
        .bind(mailbox_id)
        .bind(&starts)
        .bind(&ends)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn uids_in_ranges(
        &self,
        user_id: i64,
        mailbox_id: i64,
        ranges: &[UidRange],
    ) -> Result<Vec<i64>> {
        let pairs: Vec<_> = ranges.iter().map(|r| (r.start, r.end)).collect();
        let (starts, ends) = bounds(&pairs)?;
        self.require_mailbox(user_id, mailbox_id).await?;
        Ok(sqlx::query_scalar(
            "SELECT x.uid FROM mail_mailbox_messages x WHERE x.mailbox_id = $1 AND EXISTS \
             (SELECT 1 FROM unnest($2::bigint[], $3::bigint[]) r(s, e) WHERE x.uid BETWEEN r.s AND r.e) ORDER BY x.uid",
        )
        .bind(mailbox_id)
        .bind(&starts)
        .bind(&ends)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn uids_for_sequence(
        &self,
        user_id: i64,
        mailbox_id: i64,
        ranges: &[SeqRange],
    ) -> Result<Vec<i64>> {
        let pairs: Vec<_> = ranges.iter().map(|r| (r.start, r.end)).collect();
        let (starts, ends) = bounds(&pairs)?;
        self.require_mailbox(user_id, mailbox_id).await?;
        Ok(sqlx::query_scalar(
            "SELECT uid FROM (SELECT uid, row_number() OVER (ORDER BY uid) AS seq \
               FROM mail_mailbox_messages WHERE mailbox_id = $1) n \
             WHERE EXISTS (SELECT 1 FROM unnest($2::bigint[], $3::bigint[]) r(s, e) WHERE n.seq BETWEEN r.s AND r.e) \
             ORDER BY uid",
        )
        .bind(mailbox_id)
        .bind(&starts)
        .bind(&ends)
        .fetch_all(&self.db)
        .await?)
    }

    pub async fn sequence_number(
        &self,
        user_id: i64,
        mailbox_id: i64,
        uid: i64,
    ) -> Result<Option<i64>> {
        self.require_mailbox(user_id, mailbox_id).await?;
        Ok(sqlx::query_scalar(
            "SELECT count(*) FROM mail_mailbox_messages WHERE mailbox_id = $1 AND uid <= $2 \
             AND EXISTS (SELECT 1 FROM mail_mailbox_messages WHERE mailbox_id = $1 AND uid = $2)",
        )
        .bind(mailbox_id)
        .bind(uid)
        .fetch_optional(&self.db)
        .await?
        .filter(|count: &i64| *count > 0))
    }

    pub async fn all_uids(&self, user_id: i64, mailbox_id: i64) -> Result<Vec<i64>> {
        self.require_mailbox(user_id, mailbox_id).await?;
        Ok(sqlx::query_scalar(
            "SELECT uid FROM mail_mailbox_messages WHERE mailbox_id = $1 ORDER BY uid",
        )
        .bind(mailbox_id)
        .fetch_all(&self.db)
        .await?)
    }
}
