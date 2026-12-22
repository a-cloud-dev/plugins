use super::Mail;
use super::messages::{COLUMNS, FROM, MailboxMessage};
use crate::Result;

const MAX_CHANGES: i64 = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct ExpungedUid {
    pub uid: i64,
    pub modseq: i64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Changes {
    pub uidvalidity: i64,
    pub highestmodseq: i64,
    pub changed: Vec<MailboxMessage>,
    pub expunged: Vec<ExpungedUid>,
    pub is_truncated: bool,
}

impl Mail {
    pub async fn changes_since(
        &self,
        user_id: i64,
        mailbox_id: i64,
        since_modseq: i64,
    ) -> Result<Changes> {
        let mut tx = self.db.begin().await?;
        sqlx::query("SET TRANSACTION ISOLATION LEVEL REPEATABLE READ, READ ONLY")
            .execute(&mut *tx)
            .await?;
        let (uidvalidity, highestmodseq): (i64, i64) = sqlx::query_as(
            "SELECT uidvalidity, highestmodseq FROM mail_mailboxes WHERE id = $1 AND user_id = $2",
        )
        .bind(mailbox_id)
        .bind(user_id)
        .fetch_one(&mut *tx)
        .await?;
        let changed: Vec<MailboxMessage> = sqlx::query_as(&format!(
            "SELECT {COLUMNS} {FROM} WHERE x.mailbox_id = $1 AND x.modseq > $2 \
             ORDER BY x.modseq, x.uid LIMIT $3"
        ))
        .bind(mailbox_id)
        .bind(since_modseq)
        .bind(MAX_CHANGES + 1)
        .fetch_all(&mut *tx)
        .await?;
        let expunged: Vec<ExpungedUid> = sqlx::query_as(
            "SELECT uid, modseq FROM mail_expunged WHERE mailbox_id = $1 AND modseq > $2 \
             ORDER BY modseq, uid LIMIT $3",
        )
        .bind(mailbox_id)
        .bind(since_modseq)
        .bind(MAX_CHANGES + 1)
        .fetch_all(&mut *tx)
        .await?;
        tx.commit().await?;
        let limit = usize::try_from(MAX_CHANGES).unwrap_or(usize::MAX);
        let is_truncated = changed.len() > limit || expunged.len() > limit;
        Ok(Changes {
            uidvalidity,
            highestmodseq,
            changed: changed.into_iter().take(limit).collect(),
            expunged: expunged.into_iter().take(limit).collect(),
            is_truncated,
        })
    }
}
