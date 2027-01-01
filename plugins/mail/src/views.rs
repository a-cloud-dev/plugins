use acloud::blobs::Blob;
use acloud::prelude::*;

use crate::category::Tab;
use crate::connected::AccountRow;
use crate::conversation::Conversation;
use crate::filters::FilterRow;
use crate::forwarding::ForwardRow;
use crate::labels::LabelRow;
use crate::listing::Listing;
use crate::mailbox::{Absence, Contact, Folder, Identity, Letter};
use crate::outbox::Trouble;
use crate::prefs::Prefs;
use crate::search::Sought;
use crate::snippets::{SignatureRow, TemplateRow};
use crate::subscriptions::SubscriptionRow;
use crate::unanswered::Unanswered;

#[data]
pub struct Frame {
    pub person: String,
    pub folders: Vec<Folder>,
    pub labels: Vec<LabelRow>,
    pub identities: Vec<Identity>,
    pub signatures: Vec<SignatureRow>,
    pub prefs: Prefs,
    pub scheduled: i64,
    pub snoozed: i64,
    pub away: bool,
    pub forwards: Vec<String>,
    pub troubles: Vec<Trouble>,
    pub stuck: i64,
    pub on_the_way: i64,
    pub mailboxes: Vec<MailboxRow>,
    pub may_connect: bool,
    pub alarm: crate::signing::Alarm,
}

#[data]
pub struct MailboxRow {
    pub id: Option<String>,
    pub address: String,
    pub name: String,
    pub trouble: String,
    pub copied: bool,
    pub unread: u32,
}

#[data]
pub struct InheritedRow {
    pub id: Id,
    pub key: String,
    pub address: String,
}

#[acloud::view]
pub struct Mail {
    pub frame: Frame,
    pub place: String,
    pub query: String,
    pub searched: Vec<String>,
    pub marked: Sought,
    pub unread: bool,
    pub tabs: Vec<Tab>,
    pub list: Listing,
    pub open: Option<Conversation>,
    pub gone: bool,
    pub kept: i64,
    pub compose: String,
    pub unanswered: Vec<Unanswered>,
}

#[acloud::view]
pub struct Setup {
    pub frame: Frame,
    pub tab: String,
    pub filters: Vec<FilterRow>,
    pub forwards: Vec<ForwardRow>,
    pub absence: Absence,
    pub templates: Vec<TemplateRow>,
    pub imports: Vec<crate::import::ImportRow>,
    pub subscriptions: Vec<SubscriptionRow>,
    pub accounts: Vec<AccountRow>,
    pub inherited: Vec<InheritedRow>,
    pub signing: Option<crate::signing::SigningView>,
}

const SHOWN_BYTES: u64 = 180 * 1024;

#[acloud::view]
pub struct Original {
    pub person: String,
    pub id: String,
    pub talk: String,
    pub subject: String,
    pub message_id: String,
    pub from: Contact,
    pub at: Timestamp,
    pub text: String,
    pub cut: bool,
}

impl Original {
    pub fn read(person: String, letter: Letter, source: &Blob) -> Result<Self> {
        let bytes = source.read(0, SHOWN_BYTES as u32)?;
        Ok(Self {
            person,
            id: letter.head.id,
            talk: letter.head.talk,
            subject: letter.head.subject,
            message_id: letter.message_id.unwrap_or_default(),
            from: letter.from,
            at: letter.head.at,
            text: String::from_utf8_lossy(&bytes).into_owned(),
            cut: source.size > SHOWN_BYTES,
        })
    }
}
