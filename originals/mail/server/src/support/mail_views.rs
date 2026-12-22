use acloud_api::{
    MailAttachmentView, MailMessageView, MailPerson, MailRef, MailRowView, MailboxView,
};
use acloud_core::mail::{Mailbox, MailboxMessage, MailboxStatus, ThreadSummary};
use acloud_core::{Cloud, Error};
use acloud_mail::web::{self, Parsed, Person};

use crate::http::Result;
use crate::support::mail_blocks;

const PEOPLE_IN_ROW: usize = 3;

pub fn mailbox(mailbox: &Mailbox, status: &MailboxStatus) -> MailboxView {
    MailboxView {
        id: mailbox.id,
        name: mailbox.name.clone(),
        role: mailbox.role.clone(),
        total: status.exists,
        unseen: status.unseen,
    }
}

fn reference(message: &MailboxMessage) -> MailRef {
    MailRef {
        mailbox_id: message.mailbox_id,
        uid: message.uid,
    }
}

fn sender_name(text: &str) -> String {
    text.split(", ")
        .take(PEOPLE_IN_ROW)
        .map(|part| match part.split_once(" <") {
            Some((name, _)) if !name.is_empty() => name.trim_matches('"').to_owned(),
            _ => part.trim_matches(['<', '>']).to_owned(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn row(message: &MailboxMessage, count: i64, unseen: i64, flagged: bool) -> MailRowView {
    let recipients = message.is_draft || message.from_text.is_empty();
    MailRowView {
        message: reference(message),
        thread_id: message.thread_id,
        subject: message.subject.clone(),
        from: sender_name(if recipients {
            &message.to_text
        } else {
            &message.from_text
        }),
        preview: message.preview.clone(),
        sent_at: message.sent_at,
        count,
        unseen,
        flagged,
        has_attachment: message.has_attachment,
        draft: message.is_draft,
        labels: message.keywords.clone(),
    }
}

pub fn thread_row(summary: &ThreadSummary) -> MailRowView {
    row(
        &summary.latest,
        summary.thread_count,
        summary.thread_unseen,
        summary.thread_flagged,
    )
}

pub fn single_row(message: &MailboxMessage) -> MailRowView {
    row(message, 1, i64::from(!message.is_seen), message.is_flagged)
}

fn person(found: &Person) -> MailPerson {
    MailPerson {
        name: found.name.clone(),
        address: found.address.clone(),
    }
}

fn people(found: &[Person]) -> Vec<MailPerson> {
    found.iter().map(person).collect()
}

pub fn message(stored: &MailboxMessage, parsed: &Parsed) -> MailMessageView {
    let html = parsed.html.as_deref();
    MailMessageView {
        message: reference(stored),
        subject: if parsed.subject.is_empty() {
            stored.subject.clone()
        } else {
            parsed.subject.clone()
        },
        from: parsed.from.as_ref().map_or_else(
            || MailPerson {
                name: String::new(),
                address: stored.from_address.clone(),
            },
            person,
        ),
        to: people(&parsed.to),
        cc: people(&parsed.cc),
        bcc: people(&parsed.bcc),
        sent_at: stored.sent_at,
        seen: stored.is_seen,
        flagged: stored.is_flagged,
        answered: stored.is_answered,
        draft: stored.is_draft,
        labels: stored.keywords.clone(),
        text: parsed.text.clone(),
        body: html.map(|source| {
            mail_blocks::body(
                source,
                &mail_blocks::Origin {
                    mailbox_id: stored.mailbox_id,
                    uid: stored.uid,
                    parts: &parsed.parts,
                },
            )
        }),
        attachments: parsed
            .parts
            .iter()
            .filter(|part| !(part.is_inline && part.content_id.is_some()))
            .map(|part| MailAttachmentView {
                index: i64::try_from(part.index).unwrap_or_default(),
                name: part.name.clone(),
                content_type: part.content_type.clone(),
                size: i64::try_from(part.size).unwrap_or_default(),
            })
            .collect(),
    }
}

pub struct Loaded {
    pub stored: MailboxMessage,
    pub raw: bytes::Bytes,
}

pub async fn load(cloud: &Cloud, user_id: i64, reference: &MailRef) -> Result<Loaded> {
    let stored = cloud
        .mail
        .message(user_id, reference.mailbox_id, reference.uid)
        .await?;
    let raw = cloud.mail.raw(&stored.blob).await?;
    Ok(Loaded { stored, raw })
}

pub fn parsed(loaded: &Loaded) -> Result<Parsed> {
    web::parse(&loaded.raw).ok_or_else(|| Error::NotFound.into())
}
