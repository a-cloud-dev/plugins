use sqlx::PgConnection;

use super::summary::Summary;
use crate::Result;

const SUBJECT_WINDOW_SECONDS: i64 = 30 * 86_400;

fn keys_of(summary: &Summary) -> Vec<String> {
    let mut keys: Vec<String> = summary
        .rfc_message_id
        .iter()
        .chain(summary.in_reply_to.iter())
        .chain(summary.reference_ids.iter())
        .cloned()
        .collect();
    keys.sort_unstable();
    keys.dedup();
    keys
}

fn is_reply(summary: &Summary) -> bool {
    summary.in_reply_to.is_some()
        || !summary.reference_ids.is_empty()
        || summary.thread_subject != summary.subject.to_lowercase()
}

async fn by_subject(
    conn: &mut PgConnection,
    user_id: i64,
    summary: &Summary,
    now: i64,
) -> Result<Option<i64>> {
    if summary.thread_subject.is_empty() || !is_reply(summary) {
        return Ok(None);
    }
    Ok(sqlx::query_scalar(
        "SELECT thread_id FROM mail_messages WHERE user_id = $1 AND thread_subject = $2 AND received_at > $3 \
         ORDER BY received_at DESC LIMIT 1",
    )
    .bind(user_id)
    .bind(&summary.thread_subject)
    .bind(now - SUBJECT_WINDOW_SECONDS)
    .fetch_optional(conn)
    .await?)
}

pub(crate) async fn assign_thread(
    conn: &mut PgConnection,
    user_id: i64,
    summary: &Summary,
    now: i64,
) -> Result<i64> {
    let keys = keys_of(summary);
    let found: Vec<i64> = sqlx::query_scalar(
        "SELECT DISTINCT thread_id FROM mail_thread_ids WHERE user_id = $1 AND rfc_id = ANY($2) ORDER BY 1",
    )
    .bind(user_id)
    .bind(&keys)
    .fetch_all(&mut *conn)
    .await?;
    let thread = match found.first() {
        Some(first) => *first,
        None => match by_subject(conn, user_id, summary, now).await? {
            Some(thread) => thread,
            None => {
                sqlx::query_scalar("INSERT INTO mail_threads (user_id) VALUES ($1) RETURNING id")
                    .bind(user_id)
                    .fetch_one(&mut *conn)
                    .await?
            }
        },
    };
    if found.len() > 1 {
        merge(conn, user_id, thread, &found[1..]).await?;
    }
    sqlx::query(
        "INSERT INTO mail_thread_ids (user_id, rfc_id, thread_id) SELECT $1, k, $3 FROM unnest($2::text[]) k \
         ON CONFLICT (user_id, rfc_id) DO NOTHING",
    )
    .bind(user_id)
    .bind(&keys)
    .bind(thread)
    .execute(conn)
    .await?;
    Ok(thread)
}

async fn merge(conn: &mut PgConnection, user_id: i64, into: i64, others: &[i64]) -> Result<()> {
    sqlx::query(
        "UPDATE mail_messages SET thread_id = $1 WHERE user_id = $2 AND thread_id = ANY($3)",
    )
    .bind(into)
    .bind(user_id)
    .bind(others)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE mail_thread_ids SET thread_id = $1 WHERE user_id = $2 AND thread_id = ANY($3)",
    )
    .bind(into)
    .bind(user_id)
    .bind(others)
    .execute(&mut *conn)
    .await?;
    sqlx::query("DELETE FROM mail_threads WHERE id = ANY($1)")
        .bind(others)
        .execute(conn)
        .await?;
    Ok(())
}
