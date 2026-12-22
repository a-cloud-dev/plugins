use super::flags::Flags;

#[derive(Clone, Debug, PartialEq, Eq, sqlx::FromRow)]
pub struct MailboxMessage {
    pub mailbox_id: i64,
    pub uid: i64,
    pub modseq: i64,
    pub created_modseq: i64,
    pub message_id: i64,
    pub thread_id: i64,
    pub blob: String,
    pub size: i64,
    pub internal_date: i64,
    pub received_at: i64,
    pub sent_at: i64,
    pub rfc_message_id: Option<String>,
    pub in_reply_to: Option<String>,
    pub reference_ids: Vec<String>,
    pub subject: String,
    pub from_text: String,
    pub to_text: String,
    pub cc_text: String,
    pub from_address: String,
    pub has_attachment: bool,
    pub preview: String,
    pub is_seen: bool,
    pub is_answered: bool,
    pub is_flagged: bool,
    pub is_deleted: bool,
    pub is_draft: bool,
    pub keywords: Vec<String>,
}

impl MailboxMessage {
    pub fn flags(&self) -> Flags {
        Flags {
            seen: self.is_seen,
            answered: self.is_answered,
            flagged: self.is_flagged,
            deleted: self.is_deleted,
            draft: self.is_draft,
            keywords: self.keywords.clone(),
        }
    }
}

pub(crate) const COLUMNS: &str = "x.mailbox_id, x.uid, x.modseq, x.created_modseq, x.message_id, \
     m.thread_id, m.blob, m.size, m.internal_date, m.received_at, m.sent_at, m.rfc_message_id, \
     m.in_reply_to, m.reference_ids, m.subject, m.from_text, m.to_text, m.cc_text, m.from_address, \
     m.has_attachment, m.preview, x.is_seen, x.is_answered, x.is_flagged, x.is_deleted, x.is_draft, x.keywords";

pub(crate) const FROM: &str =
    "FROM mail_mailbox_messages x JOIN mail_messages m ON m.id = x.message_id";
