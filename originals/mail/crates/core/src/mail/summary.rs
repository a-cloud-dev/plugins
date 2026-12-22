use mail_parser::{AddressList, MessageParser};

const MAX_ID_CHARS: usize = 255;
const MAX_REFERENCES: usize = 50;
const MAX_SUBJECT_CHARS: usize = 1000;
const MAX_FROM_CHARS: usize = 2000;
const MAX_RECIPIENT_CHARS: usize = 4000;
const MAX_ADDRESSES_PER_FIELD: usize = 100;
const MAX_ADDRESS_CHARS: usize = 320;
const PREVIEW_CHARS: usize = 256;
const EARLIEST_SENT: i64 = 631_152_000;
const FUTURE_SLACK_SECONDS: i64 = 86_400;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Summary {
    pub rfc_message_id: Option<String>,
    pub in_reply_to: Option<String>,
    pub reference_ids: Vec<String>,
    pub subject: String,
    pub thread_subject: String,
    pub from_text: String,
    pub to_text: String,
    pub cc_text: String,
    pub from_address: String,
    pub sent_at: i64,
    pub has_attachment: bool,
    pub preview: String,
}

pub(crate) fn clean(text: &str, max_chars: usize) -> String {
    let mapped: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let mut collapsed = String::with_capacity(mapped.len().min(max_chars * 4));
    let mut previous_space = true;
    for c in mapped.chars() {
        if c.is_whitespace() {
            if !previous_space {
                collapsed.push(' ');
            }
            previous_space = true;
        } else {
            collapsed.push(c);
            previous_space = false;
        }
    }
    collapsed.trim_end().chars().take(max_chars).collect()
}

fn id_of(raw: &str) -> Option<String> {
    let id = raw
        .trim()
        .trim_start_matches('<')
        .trim_end_matches('>')
        .trim();
    let is_usable = !id.is_empty()
        && id.chars().count() <= MAX_ID_CHARS
        && !id.chars().any(|c| c.is_control() || c.is_whitespace());
    is_usable.then(|| id.to_lowercase())
}

fn render(list: Option<AddressList<'_>>, max_chars: usize) -> (String, String) {
    let Some(list) = list else {
        return (String::new(), String::new());
    };
    let mut parts = Vec::new();
    let mut first = String::new();
    for mailbox in list.mailboxes().take(MAX_ADDRESSES_PER_FIELD) {
        let address = clean(mailbox.address().unwrap_or_default(), MAX_ADDRESS_CHARS);
        if first.is_empty() {
            first.clone_from(&address);
        }
        let name = clean(mailbox.name().unwrap_or_default(), MAX_ADDRESS_CHARS);
        parts.push(match (name.is_empty(), address.is_empty()) {
            (_, true) => name,
            (true, false) => address,
            (false, false) => format!("{name} <{address}>"),
        });
    }
    (clean(&parts.join(", "), max_chars), first)
}

fn sane_sent(parsed: Option<i64>, received_at: i64) -> i64 {
    parsed
        .filter(|at| (EARLIEST_SENT..=received_at + FUTURE_SLACK_SECONDS).contains(at))
        .unwrap_or(received_at)
}

pub(crate) fn summarize(raw: &[u8], received_at: i64) -> Summary {
    let Some(message) = MessageParser::default().parse(raw) else {
        return Summary {
            sent_at: received_at,
            ..Summary::default()
        };
    };
    let (from_text, from_address) = render(message.from(), MAX_FROM_CHARS);
    let references = message
        .references()
        .map(|list| list.iter().filter_map(id_of).take(MAX_REFERENCES).collect())
        .unwrap_or_default();
    let subject = clean(message.subject().unwrap_or_default(), MAX_SUBJECT_CHARS);
    Summary {
        rfc_message_id: message.message_id().and_then(id_of),
        in_reply_to: message
            .in_reply_to()
            .and_then(|list| list.iter().find_map(id_of)),
        reference_ids: references,
        thread_subject: clean(message.thread_name().unwrap_or_default(), MAX_SUBJECT_CHARS)
            .to_lowercase(),
        subject,
        from_text,
        to_text: render(message.to(), MAX_RECIPIENT_CHARS).0,
        cc_text: render(message.cc(), MAX_RECIPIENT_CHARS).0,
        from_address,
        sent_at: sane_sent(message.date().map(|date| date.to_timestamp()), received_at),
        has_attachment: message.has_attachments(),
        preview: clean(
            message
                .body_preview(PREVIEW_CHARS * 4)
                .as_deref()
                .unwrap_or_default(),
            PREVIEW_CHARS,
        ),
    }
}
