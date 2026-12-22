use bytes::Bytes;

use super::Mail;
use super::append::{Appended, Placement, Prepared, check_quota, insert_and_place};
use super::flags::Flags;
use super::lock::{lock_one, user_turn};
use super::mailboxes::Role;
use super::rules::evaluate;
use crate::notifications::{NewNotification, Notifications};
use crate::{Error, Result};

pub const MAX_MESSAGE_BYTES: i64 = 50 * 1024 * 1024;
pub const MAX_RECIPIENTS: usize = 1000;
const MAX_KEY_BYTES: usize = 200;

#[derive(Clone, Debug, Default)]
pub struct DeliveryOptions {
    pub key: Option<String>,
    pub role: Option<Role>,
    pub flags: Flags,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecipientOutcome {
    Delivered(Appended),
    Duplicate,
    QuotaExceeded,
    Rejected,
    Temporary,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeliveryReport {
    pub blob: String,
    pub size: i64,
    pub recipients: Vec<(i64, RecipientOutcome)>,
}

async fn is_active(conn: &mut sqlx::PgConnection, user_id: i64) -> Result<bool> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM users WHERE id = $1 AND NOT is_disabled AND deleted_at IS NULL AND NOT is_team)",
    )
    .bind(user_id)
    .fetch_one(conn)
    .await?)
}

fn outcome_of(result: Result<RecipientOutcome>, user_id: i64) -> RecipientOutcome {
    match result {
        Ok(outcome) => outcome,
        Err(Error::QuotaExceeded) => RecipientOutcome::QuotaExceeded,
        Err(Error::NotFound) => RecipientOutcome::Rejected,
        Err(error) => {
            tracing::warn!(%error, user_id, "a delivery failed and can be retried");
            RecipientOutcome::Temporary
        }
    }
}

impl Mail {
    async fn is_active(&self, user_id: i64) -> Result<bool> {
        is_active(&mut *self.db.acquire().await?, user_id).await
    }

    pub async fn deliver(&self, recipients: &[i64], raw: Bytes) -> Result<DeliveryReport> {
        self.deliver_with(recipients, raw, &DeliveryOptions::default())
            .await
    }

    pub async fn deliver_with(
        &self,
        recipients: &[i64],
        raw: Bytes,
        options: &DeliveryOptions,
    ) -> Result<DeliveryReport> {
        if recipients.is_empty() || recipients.len() > MAX_RECIPIENTS {
            return Err(Error::invalid("recipients", "use 1 to 1000 recipients"));
        }
        if let Some(key) = &options.key
            && (key.is_empty() || key.len() > MAX_KEY_BYTES || key.chars().any(char::is_control))
        {
            return Err(Error::invalid("key", "the delivery key is not usable"));
        }
        let flags = options.flags.normalized()?;
        let prepared = self.prepare(&raw).await?;
        let role = options.role.unwrap_or(Role::Inbox);
        let mut seen = Vec::with_capacity(recipients.len());
        let mut outcomes = Vec::with_capacity(recipients.len());
        for user_id in recipients {
            if seen.contains(user_id) {
                continue;
            }
            seen.push(*user_id);
            let result = self
                .deliver_one(*user_id, role, &flags, options.key.as_deref(), &prepared)
                .await;
            let outcome = outcome_of(result, *user_id);
            if role == Role::Inbox
                && let RecipientOutcome::Delivered(appended) = &outcome
            {
                self.after_delivery(*user_id, appended, &prepared, &raw)
                    .await;
            }
            outcomes.push((*user_id, outcome));
        }
        Ok(DeliveryReport {
            blob: prepared.blob.hash,
            size: prepared.blob.size,
            recipients: outcomes,
        })
    }

    async fn after_delivery(
        &self,
        user_id: i64,
        appended: &Appended,
        prepared: &Prepared,
        raw: &[u8],
    ) {
        self.announce(user_id, appended, prepared).await;
        if let Err(error) = Box::pin(self.vacation_reply(user_id, &prepared.summary, raw)).await {
            tracing::warn!(%error, user_id, "the vacation reply failed");
        }
    }

    async fn target_of(
        &self,
        user_id: i64,
        role: Role,
        flags: &Flags,
        prepared: &Prepared,
    ) -> Result<(i64, Flags)> {
        let rules = if role == Role::Inbox {
            self.rules(user_id).await?
        } else {
            Vec::new()
        };
        let verdict = evaluate(&rules, &prepared.summary);
        let mailbox_id = match verdict.mailbox_id {
            Some(target) => target,
            None => self.mailbox_by_role(user_id, role).await?.id,
        };
        let mut flags = flags.clone();
        flags.seen |= verdict.seen;
        flags.flagged |= verdict.flagged;
        Ok((mailbox_id, flags))
    }

    async fn announce(&self, user_id: i64, appended: &Appended, prepared: &Prepared) {
        let href = format!(
            "/mail/folders/{}?thread={}",
            appended.mailbox_id, appended.thread_id
        );
        let from = prepared.summary.from_text.clone();
        let subject = prepared.summary.subject.clone();
        let pushed = Notifications::new(self.db.clone())
            .push(
                user_id,
                NewNotification {
                    app: "mail",
                    kind: "received",
                    title: &format!("{from}: {subject}"),
                    details: std::collections::BTreeMap::from([
                        ("from".to_owned(), from),
                        ("subject".to_owned(), subject),
                    ]),
                    href: Some(&href),
                },
            )
            .await;
        if let Err(error) = pushed {
            tracing::warn!(%error, user_id, "new mail could not be announced");
        }
    }

    async fn deliver_one(
        &self,
        user_id: i64,
        role: Role,
        flags: &Flags,
        key: Option<&str>,
        prepared: &Prepared,
    ) -> Result<RecipientOutcome> {
        if !self.is_active(user_id).await? {
            return Ok(RecipientOutcome::Rejected);
        }
        let (mailbox_id, flags) = self.target_of(user_id, role, flags, prepared).await?;
        let flags = &flags;
        let usage = self.files_usage(user_id).await?;
        let mut tx = self.db.begin().await?;
        user_turn(&mut tx, user_id).await?;
        if !is_active(&mut tx, user_id).await? {
            return Ok(RecipientOutcome::Rejected);
        }
        if let Some(key) = key {
            let is_known: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM mail_messages WHERE user_id = $1 AND delivery_key = $2)",
            )
            .bind(user_id)
            .bind(key)
            .fetch_one(&mut *tx)
            .await?;
            if is_known {
                return Ok(RecipientOutcome::Duplicate);
            }
        }
        let mailbox = lock_one(&mut tx, user_id, mailbox_id).await?;
        check_quota(&mut tx, usage, user_id, prepared.blob.size).await?;
        let placement = Placement {
            user_id,
            mailbox,
            flags,
            internal_date: prepared.received_at,
            delivery_key: key,
        };
        let outcome = match insert_and_place(&mut tx, &placement, prepared).await? {
            Some(appended) => RecipientOutcome::Delivered(appended),
            None => RecipientOutcome::Duplicate,
        };
        tx.commit().await?;
        Ok(outcome)
    }
}
