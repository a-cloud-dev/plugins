use sqlx::PgConnection;

use super::Mail;
use super::expunge::remove_rows;
use super::lock::{allocate_uids, lock_mailboxes};
use super::notify::notify;
use crate::{Error, Result};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transferred {
    pub uidvalidity: i64,
    pub modseq: i64,
    pub pairs: Vec<(i64, i64)>,
    pub source_modseq: Option<i64>,
}

async fn source_uids(conn: &mut PgConnection, mailbox_id: i64, uids: &[i64]) -> Result<Vec<i64>> {
    Ok(sqlx::query_scalar(
        "SELECT uid FROM mail_mailbox_messages WHERE mailbox_id = $1 AND uid = ANY($2) ORDER BY uid",
    )
    .bind(mailbox_id)
    .bind(uids)
    .fetch_all(conn)
    .await?)
}

async fn transfer(
    mail: &Mail,
    user_id: i64,
    from: i64,
    uids: &[i64],
    to: i64,
    is_move: bool,
) -> Result<Transferred> {
    if is_move && from == to {
        return Err(Error::invalid(
            "mailbox",
            "choose another mailbox to move to",
        ));
    }
    let mut tx = mail.db.begin().await?;
    let locked = lock_mailboxes(&mut tx, user_id, &[from, to]).await?;
    let destination = *locked.iter().find(|m| m.id == to).ok_or(Error::NotFound)?;
    let found = source_uids(&mut tx, from, uids).await?;
    if found.is_empty() {
        return Ok(Transferred {
            uidvalidity: destination.uidvalidity,
            modseq: destination.highestmodseq,
            pairs: Vec::new(),
            source_modseq: None,
        });
    }
    let count = i64::try_from(found.len()).unwrap_or(i64::MAX);
    let (first, modseq) = allocate_uids(&mut tx, &destination, count).await?;
    sqlx::query(
        "INSERT INTO mail_mailbox_messages (mailbox_id, uid, message_id, modseq, created_modseq, \
           is_seen, is_answered, is_flagged, is_deleted, is_draft, keywords) \
         SELECT $3, $4 + (row_number() OVER (ORDER BY uid)) - 1, message_id, $5, $5, \
           is_seen, is_answered, is_flagged, is_deleted, is_draft, keywords \
         FROM mail_mailbox_messages WHERE mailbox_id = $1 AND uid = ANY($2)",
    )
    .bind(from)
    .bind(&found)
    .bind(to)
    .bind(first)
    .bind(modseq)
    .execute(&mut *tx)
    .await?;
    notify(&mut tx, user_id, to, modseq).await?;
    let source_modseq = if is_move {
        Some(
            remove_rows(&mut tx, user_id, from, &found, false)
                .await?
                .modseq,
        )
    } else {
        None
    };
    tx.commit().await?;
    let pairs = found.into_iter().zip(first..).collect();
    Ok(Transferred {
        uidvalidity: destination.uidvalidity,
        modseq,
        pairs,
        source_modseq,
    })
}

impl Mail {
    pub async fn copy_messages(
        &self,
        user_id: i64,
        from: i64,
        uids: &[i64],
        to: i64,
    ) -> Result<Transferred> {
        transfer(self, user_id, from, uids, to, false).await
    }

    pub async fn move_messages(
        &self,
        user_id: i64,
        from: i64,
        uids: &[i64],
        to: i64,
    ) -> Result<Transferred> {
        transfer(self, user_id, from, uids, to, true).await
    }
}
