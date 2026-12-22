use sqlx::PgConnection;

use crate::{Error, Result};

const MAX_UID: i64 = 4_294_967_295;

#[derive(Clone, Copy, Debug, sqlx::FromRow)]
pub(crate) struct Locked {
    pub id: i64,
    pub uidvalidity: i64,
    pub uidnext: i64,
    pub highestmodseq: i64,
}

pub(crate) async fn user_turn(conn: &mut PgConnection, user_id: i64) -> Result<()> {
    sqlx::query("SELECT pg_advisory_xact_lock($1)::text")
        .bind(user_id)
        .fetch_one(conn)
        .await?;
    Ok(())
}

pub(crate) async fn lock_mailboxes(
    conn: &mut PgConnection,
    user_id: i64,
    ids: &[i64],
) -> Result<Vec<Locked>> {
    let mut wanted = ids.to_vec();
    wanted.sort_unstable();
    wanted.dedup();
    let rows: Vec<Locked> = sqlx::query_as(
        "SELECT id, uidvalidity, uidnext, highestmodseq FROM mail_mailboxes \
         WHERE id = ANY($1) AND user_id = $2 ORDER BY id FOR UPDATE",
    )
    .bind(&wanted)
    .bind(user_id)
    .fetch_all(conn)
    .await?;
    if rows.len() == wanted.len() {
        Ok(rows)
    } else {
        Err(Error::NotFound)
    }
}

pub(crate) async fn lock_one(
    conn: &mut PgConnection,
    user_id: i64,
    mailbox_id: i64,
) -> Result<Locked> {
    lock_mailboxes(conn, user_id, &[mailbox_id])
        .await?
        .into_iter()
        .next()
        .ok_or(Error::NotFound)
}

pub(crate) async fn next_modseq(conn: &mut PgConnection, mailbox_id: i64) -> Result<i64> {
    Ok(sqlx::query_scalar(
        "UPDATE mail_mailboxes SET highestmodseq = highestmodseq + 1 WHERE id = $1 RETURNING highestmodseq",
    )
    .bind(mailbox_id)
    .fetch_one(conn)
    .await?)
}

pub(crate) async fn allocate_uids(
    conn: &mut PgConnection,
    mailbox: &Locked,
    count: i64,
) -> Result<(i64, i64)> {
    if mailbox.uidnext + count - 1 > MAX_UID {
        return Err(Error::invalid("mailbox", "the mailbox ran out of uids"));
    }
    let modseq: i64 = sqlx::query_scalar(
        "UPDATE mail_mailboxes SET uidnext = uidnext + $2, highestmodseq = highestmodseq + 1 \
         WHERE id = $1 RETURNING highestmodseq",
    )
    .bind(mailbox.id)
    .bind(count)
    .fetch_one(conn)
    .await?;
    Ok((mailbox.uidnext, modseq))
}
