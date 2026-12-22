use bytes::Bytes;
use mail_builder::MessageBuilder;

use super::Mail;
use super::deliver::DeliveryOptions;
use super::queue::NewQueued;
use super::summary::Summary;
use crate::secret::{random_token, unix_now};
use crate::{Error, Result};

const SILENCE_SECONDS: i64 = 7 * 86_400;
const MACHINE_SENDERS: [&str; 5] = [
    "noreply",
    "no-reply",
    "donotreply",
    "mailer-daemon",
    "postmaster",
];
const BULK_HEADERS: [&str; 4] = [
    "auto-submitted:",
    "list-id:",
    "precedence: bulk",
    "x-auto-response-suppress:",
];

#[derive(Clone, Debug, Default, PartialEq, Eq, sqlx::FromRow)]
pub struct Vacation {
    pub is_enabled: bool,
    pub subject: String,
    pub body: String,
    pub starts_at: Option<i64>,
    pub ends_at: Option<i64>,
}

impl Vacation {
    fn is_active(&self, now: i64) -> bool {
        self.is_enabled
            && self.starts_at.is_none_or(|start| now >= start)
            && self.ends_at.is_none_or(|end| now <= end)
    }
}

fn is_machine(address: &str) -> bool {
    let local = address
        .split('@')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    address.is_empty() || MACHINE_SENDERS.iter().any(|name| local.contains(name))
}

fn is_bulk(raw: &[u8]) -> bool {
    let end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .unwrap_or(raw.len().min(16_384));
    let head = String::from_utf8_lossy(&raw[..end]).to_ascii_lowercase();
    head.lines().any(|line| {
        let compact: String = line.split_whitespace().collect::<Vec<_>>().join(" ");
        BULK_HEADERS.iter().any(|name| compact.starts_with(name))
            || compact.starts_with("precedence: junk")
            || compact.starts_with("precedence: list")
    })
}

impl Mail {
    pub async fn vacation(&self, user_id: i64) -> Result<Vacation> {
        let found: Option<Vacation> = sqlx::query_as(
            "SELECT is_enabled, subject, body, starts_at, ends_at FROM mail_vacation WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_optional(&self.db)
        .await?;
        Ok(found.unwrap_or_default())
    }

    pub async fn set_vacation(&self, user_id: i64, vacation: &Vacation) -> Result<()> {
        if vacation
            .starts_at
            .zip(vacation.ends_at)
            .is_some_and(|(start, end)| end < start)
        {
            return Err(Error::invalid("endsAt", "the end is before the start"));
        }
        sqlx::query(
            "INSERT INTO mail_vacation (user_id, is_enabled, subject, body, starts_at, ends_at) \
             VALUES ($1, $2, $3, $4, $5, $6) ON CONFLICT (user_id) DO UPDATE SET \
             is_enabled = EXCLUDED.is_enabled, subject = EXCLUDED.subject, body = EXCLUDED.body, \
             starts_at = EXCLUDED.starts_at, ends_at = EXCLUDED.ends_at",
        )
        .bind(user_id)
        .bind(vacation.is_enabled)
        .bind(
            vacation
                .subject
                .chars()
                .filter(|c| !c.is_control())
                .take(200)
                .collect::<String>(),
        )
        .bind(vacation.body.chars().take(4000).collect::<String>())
        .bind(vacation.starts_at)
        .bind(vacation.ends_at)
        .execute(&self.db)
        .await?;
        Ok(())
    }

    async fn first_reply_today(&self, user_id: i64, sender: &str, now: i64) -> Result<bool> {
        let claimed: Option<i64> = sqlx::query_scalar(
            "INSERT INTO mail_vacation_sent (user_id, sender, sent_at) VALUES ($1, $2, $3) \
             ON CONFLICT (user_id, sender) DO UPDATE SET sent_at = EXCLUDED.sent_at \
             WHERE mail_vacation_sent.sent_at < $4 RETURNING sent_at",
        )
        .bind(user_id)
        .bind(sender)
        .bind(now)
        .bind(now - SILENCE_SECONDS)
        .fetch_optional(&self.db)
        .await?;
        Ok(claimed.is_some())
    }

    pub(crate) async fn vacation_reply(
        &self,
        user_id: i64,
        summary: &Summary,
        raw: &[u8],
    ) -> Result<()> {
        let now = unix_now();
        let vacation = self.vacation(user_id).await?;
        let sender = summary.from_address.to_ascii_lowercase();
        if !vacation.is_active(now) || is_machine(&sender) || is_bulk(raw) {
            return Ok(());
        }
        let own = self.addresses_of(user_id).await?;
        let Some(primary) = own
            .iter()
            .find(|a| a.kind == "primary")
            .or_else(|| own.first())
        else {
            return Ok(());
        };
        let me = format!("{}@{}", primary.local_part, primary.domain);
        if own
            .iter()
            .any(|a| format!("{}@{}", a.local_part, a.domain) == sender)
            || !self.first_reply_today(user_id, &sender, now).await?
        {
            return Ok(());
        }
        let reply = reply_for(&vacation, summary, &me, &primary.domain, &sender)?;
        self.send_reply(user_id, &sender, reply).await
    }

    async fn send_reply(&self, user_id: i64, sender: &str, reply: Bytes) -> Result<()> {
        match self.resolve_recipient(sender).await? {
            Some(local) => {
                Box::pin(self.deliver_with(&[local], reply, &DeliveryOptions::default())).await?;
            }
            None => {
                self.enqueue(NewQueued {
                    user_id: Some(user_id),
                    envelope_from: String::new(),
                    recipients: vec![sender.to_owned()],
                    raw: reply,
                    dsn_needed: false,
                })
                .await?;
            }
        }
        Ok(())
    }
}

fn reply_for(
    vacation: &Vacation,
    summary: &Summary,
    me: &str,
    domain: &str,
    sender: &str,
) -> Result<Bytes> {
    let subject = if vacation.subject.is_empty() {
        format!("Re: {}", summary.subject)
    } else {
        vacation.subject.clone()
    };
    let id = format!("{}@{domain}", random_token(16).to_lowercase());
    let mut builder = MessageBuilder::new()
        .message_id(id)
        .from(me.to_owned())
        .to(sender.to_owned())
        .subject(subject)
        .header(
            "Auto-Submitted",
            mail_builder::headers::raw::Raw::new("auto-replied"),
        )
        .text_body(vacation.body.clone());
    if let Some(parent) = &summary.rfc_message_id {
        builder = builder.in_reply_to(parent.clone());
    }
    let built = builder
        .write_to_vec()
        .map_err(|_| Error::invalid("vacation", "the reply could not be built"))?;
    Ok(Bytes::from(built))
}
