use super::Mail;
use crate::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct MailboxStatus {
    pub exists: i64,
    pub unseen: i64,
    pub size: i64,
    pub uidnext: i64,
    pub uidvalidity: i64,
    pub highestmodseq: i64,
}

impl Mail {
    pub async fn mailbox_status(&self, user_id: i64, id: i64) -> Result<MailboxStatus> {
        Ok(sqlx::query_as(
            "SELECT (SELECT count(*) FROM mail_mailbox_messages x WHERE x.mailbox_id = b.id) AS exists, \
                    (SELECT count(*) FROM mail_mailbox_messages x WHERE x.mailbox_id = b.id AND NOT x.is_seen) AS unseen, \
                    (SELECT COALESCE(sum(m.size), 0)::bigint FROM mail_mailbox_messages x \
                       JOIN mail_messages m ON m.id = x.message_id WHERE x.mailbox_id = b.id) AS size, \
                    b.uidnext, b.uidvalidity, b.highestmodseq \
             FROM mail_mailboxes b WHERE b.id = $2 AND b.user_id = $1",
        )
        .bind(user_id)
        .bind(id)
        .fetch_one(&self.db)
        .await?)
    }
}
