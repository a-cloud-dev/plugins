use super::{Home, Reader};
use crate::Result;
use crate::files::Usage;

const MAX_ITEMS: usize = 6;
const NEW_SHARE_SECONDS: i64 = 14 * 86_400;
const STORAGE_PERCENT: i64 = 90;
const NOTICE_LOOKUP: i64 = 20;

const NEW_SHARES: &str = "SELECT s.id, s.node_id, n.name, n.is_dir, u.display_name, s.created_at
     FROM shares s
     JOIN nodes n ON n.id = s.node_id
     JOIN users u ON u.id = s.sharer_id
     WHERE (s.user_id = $1 OR s.group_id IN (SELECT group_id FROM group_members WHERE user_id = $1))
       AND s.created_at > $2 AND s.sharer_id <> $1 AND n.trashed_at IS NULL
       AND (s.expires_at IS NULL OR s.expires_at > $3)
     ORDER BY s.created_at DESC LIMIT 6";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Waiting {
    Invitation {
        id: String,
        event_id: String,
        calendar_id: String,
        uid: String,
        title: String,
        start_ms: i64,
        organizer: String,
    },
    Notice {
        id: i64,
        kind: String,
        message: String,
        at: i64,
    },
    Shared {
        id: i64,
        file_id: i64,
        name: String,
        by: String,
        at: i64,
        is_dir: bool,
    },
    Storage {
        used_bytes: i64,
        quota_bytes: i64,
    },
}

fn is_nearly_full(usage: &Usage) -> Option<Waiting> {
    let quota = usage.quota.filter(|quota| *quota > 0)?;
    (usage.used.saturating_mul(100) / quota >= STORAGE_PERCENT).then_some(Waiting::Storage {
        used_bytes: usage.used,
        quota_bytes: quota,
    })
}

impl Home {
    async fn invitations(&self, reader: Reader<'_>) -> Result<Vec<Waiting>> {
        Ok(self
            .calendars
            .open_invitations(reader.id, MAX_ITEMS)
            .await?
            .into_iter()
            .map(|invitation| Waiting::Invitation {
                id: format!("invitation-{}", invitation.event_id),
                event_id: invitation.event_id,
                calendar_id: invitation.calendar_id,
                uid: invitation.uid,
                title: invitation.title,
                start_ms: invitation.start_ms,
                organizer: if invitation.organizer_name.is_empty() {
                    invitation.organizer_email
                } else {
                    invitation.organizer_name
                },
            })
            .collect())
    }

    async fn new_shares(&self, user: i64, now: i64) -> Result<Vec<Waiting>> {
        let rows: Vec<(i64, i64, String, bool, String, i64)> = sqlx::query_as(NEW_SHARES)
            .bind(user)
            .bind(now - NEW_SHARE_SECONDS)
            .bind(now)
            .fetch_all(&self.db)
            .await?;

        Ok(rows
            .into_iter()
            .map(|(id, file_id, name, is_dir, by, at)| Waiting::Shared {
                id,
                file_id,
                name,
                by,
                at,
                is_dir,
            })
            .collect())
    }

    async fn unread_notices(&self, user: i64) -> Result<Vec<Waiting>> {
        Ok(self
            .notices
            .list(user, NOTICE_LOOKUP)
            .await?
            .into_iter()
            .filter(|notice| notice.read_at.is_none())
            .map(|notice| Waiting::Notice {
                id: notice.id,
                kind: notice.kind,
                message: notice.message,
                at: notice.created_at,
            })
            .collect())
    }

    pub(super) async fn waiting(&self, reader: Reader<'_>, now: i64) -> Result<Vec<Waiting>> {
        let (invitations, notices, shares, usage) = tokio::join!(
            self.invitations(reader),
            self.unread_notices(reader.id),
            self.new_shares(reader.id, now),
            self.files.usage(reader.id),
        );
        let mut all = invitations.unwrap_or_default();
        all.extend(notices.unwrap_or_default());
        all.extend(shares.unwrap_or_default());
        all.extend(usage.ok().as_ref().and_then(is_nearly_full));
        all.truncate(MAX_ITEMS);

        Ok(all)
    }
}
