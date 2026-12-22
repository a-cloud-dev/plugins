use acloud_api::{MailDestination, MailRef};
use acloud_core::mail::{FlagOp, Flags, Query as MailQuery, Role};
use acloud_core::{Cloud, Error};
use acloud_mail::web;
use axum::body::Body;
use axum::http::{HeaderValue, header};
use axum::response::Response;
use laravel::prelude::*;

use crate::http::{Failure, Result};
use crate::support::Account;
use crate::support::content::disposition;
use crate::support::mail_views::{self, load};

const MAX_BATCH: usize = 500;
const FRAME_POLICY: &str = "default-src 'none'; style-src 'unsafe-inline'; font-src data:; \
     frame-ancestors 'self'; sandbox allow-same-origin allow-popups allow-popups-to-escape-sandbox";
const IMAGES_LOCAL: &str = "img-src 'self' data:";
const ACTIVE_TYPES: [&str; 6] = [
    "text/html",
    "image/svg+xml",
    "application/xhtml+xml",
    "text/xml",
    "application/xml",
    "text/javascript",
];

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct FlagInput {
    mailbox_id: i64,
    #[validate(max_items(500))]
    uids: Vec<i64>,
    thread_id: Option<i64>,
    #[validate(required, one_of("seen", "flagged"))]
    flag: String,
    value: bool,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct MoveInput {
    mailbox_id: i64,
    #[validate(max_items(500))]
    uids: Vec<i64>,
    thread_id: Option<i64>,
    #[validate(required)]
    #[validate(one_of("inbox", "archive", "junk", "trash", "delete", "folder"))]
    to: String,
    target_id: Option<i64>,
}

fn destination(text: &str) -> MailDestination {
    match text {
        "inbox" => MailDestination::Inbox,
        "archive" => MailDestination::Archive,
        "junk" => MailDestination::Junk,
        "trash" => MailDestination::Trash,
        "folder" => MailDestination::Folder,
        _ => MailDestination::Delete,
    }
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct LabelInput {
    mailbox_id: i64,
    #[validate(max_items(500))]
    uids: Vec<i64>,
    thread_id: Option<i64>,
    #[validate(required, max_length(40))]
    label: String,
    value: bool,
}

fn atom(text: &str) -> Option<String> {
    let cleaned: String = text
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_whitespace() { '-' } else { c })
        .collect();
    let ok = !cleaned.is_empty()
        && cleaned
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    ok.then_some(cleaned)
}

pub async fn labels(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<LabelInput>,
) -> Result<StatusCode> {
    let me = account.user.id;
    let label = atom(&input.label).ok_or_else(|| Failure::invalid("label", "invalid"))?;
    let uids = targets(&cloud, me, input.mailbox_id, &input.uids, input.thread_id).await?;
    let flags = Flags {
        keywords: vec![label],
        ..Flags::default()
    };
    let op = if input.value {
        FlagOp::Add(flags)
    } else {
        FlagOp::Remove(flags)
    };
    cloud
        .mail
        .store_flags(me, input.mailbox_id, &uids, &op, None)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

async fn targets(
    cloud: &Cloud,
    user_id: i64,
    mailbox_id: i64,
    uids: &[i64],
    thread_id: Option<i64>,
) -> Result<Vec<i64>> {
    let Some(thread) = thread_id else {
        return Ok(uids.to_vec());
    };
    let query = MailQuery {
        thread_id: Some(thread),
        limit: Some(i64::try_from(MAX_BATCH).unwrap_or(500)),
        ..MailQuery::default()
    };
    let found = cloud.mail.search(user_id, Some(mailbox_id), &query).await?;
    Ok(found.iter().map(|message| message.uid).collect())
}

pub async fn flags(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<FlagInput>,
) -> Result<StatusCode> {
    let me = account.user.id;
    let uids = targets(&cloud, me, input.mailbox_id, &input.uids, input.thread_id).await?;
    let flags = if input.flag == "seen" {
        Flags::seen()
    } else {
        Flags {
            flagged: true,
            ..Flags::default()
        }
    };
    let op = if input.value {
        FlagOp::Add(flags)
    } else {
        FlagOp::Remove(flags)
    };
    cloud
        .mail
        .store_flags(me, input.mailbox_id, &uids, &op, None)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

fn role_of(destination: MailDestination) -> Option<Role> {
    match destination {
        MailDestination::Inbox => Some(Role::Inbox),
        MailDestination::Archive => Some(Role::Archive),
        MailDestination::Junk => Some(Role::Junk),
        MailDestination::Trash => Some(Role::Trash),
        MailDestination::Delete | MailDestination::Folder => None,
    }
}

pub async fn relocate(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<MoveInput>,
) -> Result<StatusCode> {
    let me = account.user.id;
    let source = cloud.mail.mailbox(me, input.mailbox_id).await?;
    let uids = targets(&cloud, me, source.id, &input.uids, input.thread_id).await?;
    if uids.is_empty() {
        return Ok(StatusCode::NO_CONTENT);
    }
    if destination(&input.to) == MailDestination::Folder {
        let wanted = input
            .target_id
            .ok_or_else(|| Failure::invalid("targetId", "required"))?;
        let target = cloud.mail.mailbox(me, wanted).await?;
        cloud
            .mail
            .move_messages(me, source.id, &uids, target.id)
            .await?;
        return Ok(StatusCode::NO_CONTENT);
    }
    let role = role_of(destination(&input.to));
    let in_trash_or_drafts = matches!(source.role(), Some(Role::Trash | Role::Drafts));
    let discards = role.is_none() || (role == Some(Role::Trash) && in_trash_or_drafts);
    if discards {
        cloud.mail.remove_messages(me, source.id, &uids).await?;
    } else if let Some(role) = role {
        let target = cloud.mail.mailbox_by_role(me, role).await?;
        cloud
            .mail
            .move_messages(me, source.id, &uids, target.id)
            .await?;
    }

    Ok(StatusCode::NO_CONTENT)
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn document(parsed: &web::Parsed, address: &MailRef) -> String {
    let head = "<meta charset=\"utf-8\"><meta name=\"referrer\" content=\"no-referrer\"><base target=\"_blank\">";
    match &parsed.html {
        Some(html) => {
            let cleaned = web::html::quotable(html);
            let rewritten = web::inline_images(&cleaned, &parsed.parts, |index| {
                format!(
                    "/mail/messages/{}/{}/attachments/{index}?inline=1",
                    address.mailbox_id, address.uid
                )
            });
            format!("{head}{rewritten}")
        }
        None => format!(
            "{head}<div style=\"white-space:pre-wrap;font:14px/1.5 system-ui,sans-serif\">{}</div>",
            escape(&parsed.text)
        ),
    }
}

fn frame(html: String) -> Result<Response> {
    let policy = format!("{FRAME_POLICY}; {IMAGES_LOCAL}");
    Response::builder()
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .header(header::CONTENT_SECURITY_POLICY, policy)
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::REFERRER_POLICY, "no-referrer")
        .header(header::CACHE_CONTROL, "private, no-store")
        .body(Body::from(html))
        .map_err(|error| laravel::Error::msg(error.to_string()).into())
}

#[laravel::query]
pub struct Inline {
    pub inline: Option<u8>,
}

fn raster(content_type: &str) -> bool {
    matches!(
        content_type,
        "image/png" | "image/jpeg" | "image/gif" | "image/webp"
    )
}

pub async fn attachment(
    Authenticated(account): Authenticated<Account>,
    Params((mailbox_id, uid, index)): Params<(i64, i64, usize)>,
    Query(wanted): Query<Inline>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let reference = MailRef { mailbox_id, uid };
    let loaded = load(&cloud, account.user.id, &reference).await?;
    let (part, data) = web::attachment(&loaded.raw, index).ok_or(Error::NotFound)?;
    let is_inline = wanted.inline == Some(1) && raster(&part.content_type);
    let content_type = if ACTIVE_TYPES.contains(&part.content_type.as_str()) {
        "application/octet-stream"
    } else {
        part.content_type.as_str()
    };
    let content_type = HeaderValue::from_str(content_type)
        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
    Response::builder()
        .header(header::CONTENT_TYPE, content_type)
        .header(
            header::CONTENT_DISPOSITION,
            disposition(&part.name, is_inline),
        )
        .header(
            header::CONTENT_SECURITY_POLICY,
            "sandbox; default-src 'none'",
        )
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "private, no-store")
        .body(Body::from(data))
        .map_err(|error| laravel::Error::msg(error.to_string()).into())
}

#[laravel::query]
pub struct Download {
    pub download: Option<u8>,
}

pub async fn source(
    Authenticated(account): Authenticated<Account>,
    Params((mailbox_id, uid)): Params<(i64, i64)>,
    Query(wanted): Query<Download>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let loaded = load(&cloud, account.user.id, &MailRef { mailbox_id, uid }).await?;
    let saving = wanted.download == Some(1);
    let (kind, disposition_value) = if saving {
        (
            "message/rfc822",
            format!("attachment; filename=\"message-{uid}.eml\""),
        )
    } else {
        ("text/plain; charset=utf-8", "inline".to_owned())
    };
    Response::builder()
        .header(header::CONTENT_TYPE, kind)
        .header(header::CONTENT_DISPOSITION, disposition_value)
        .header(
            header::CONTENT_SECURITY_POLICY,
            "sandbox; default-src 'none'",
        )
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::CACHE_CONTROL, "private, no-store")
        .body(Body::from(loaded.raw))
        .map_err(|error| laravel::Error::msg(error.to_string()).into())
}

fn person_line(people: &[web::Person]) -> String {
    people
        .iter()
        .map(|p| {
            if p.name.is_empty() {
                p.address.clone()
            } else {
                format!("{} <{}>", p.name, p.address)
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub async fn print(
    Authenticated(account): Authenticated<Account>,
    Params((mailbox_id, uid)): Params<(i64, i64)>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let reference = MailRef { mailbox_id, uid };
    let loaded = load(&cloud, account.user.id, &reference).await?;
    let parsed = mail_views::parsed(&loaded)?;
    let from = parsed.from.iter().cloned().collect::<Vec<_>>();
    let rows = [
        ("From", person_line(&from)),
        ("To", person_line(&parsed.to)),
        ("Cc", person_line(&parsed.cc)),
        ("Subject", parsed.subject.clone()),
    ];
    let head: String = rows
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| format!("<tr><th>{name}</th><td>{}</td></tr>", escape(value)))
        .collect();
    let body = document(&parsed, &reference);
    let page = format!(
        "<!doctype html><html><head><meta charset=\"utf-8\"><title>{}</title><style>body{{font:14px/1.5 system-ui,sans-serif;margin:24px}}th{{text-align:left;color:#555;padding-right:12px;vertical-align:top}}hr{{margin:16px 0}}</style></head><body><table>{head}</table><hr>{body}</body></html>",
        escape(&parsed.subject)
    );
    frame(page)
}
