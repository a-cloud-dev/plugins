use acloud_api::{MailComposeFields, MailDraftSaved, MailRef};
use acloud_core::mail::{FlagOp, Flags};
use acloud_core::{Cloud, Error};
use acloud_mail::web::{self, Attachment, Outgoing, Recipient, SendError, WebMail};
use laravel::http::UploadedFile;
use laravel::prelude::*;

use crate::http::{Failure, Result};
use crate::support::Account;
use crate::support::calendar_views::parse_body;
use crate::support::mail_views::load;

const MAX_ATTACHMENT_BYTES: usize = 20 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct Compose {
    #[validate(required, max_length(2000000))]
    fields: String,
    #[validate(max_items(20), max_kilobytes(20480))]
    files: Option<Vec<UploadedFile>>,
    #[validate(max_items(10), max_kilobytes(10240))]
    inline: Option<Vec<UploadedFile>>,
}

fn people(field: &str, texts: &[String]) -> Result<Vec<Recipient>> {
    texts
        .iter()
        .map(|text| web::recipient(text).map_err(|_| Failure::invalid(field, "address")))
        .collect()
}

fn media_type(claimed: Option<&str>) -> String {
    let essence = claimed
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let is_token = |part: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+.-_".contains(c))
    };
    match essence.split_once('/') {
        Some((kind, subtype)) if is_token(kind) && is_token(subtype) => essence,
        _ => "application/octet-stream".to_owned(),
    }
}

async fn from_files(
    cloud: &Cloud,
    user_id: i64,
    ids: &[i64],
    total: &mut usize,
) -> Result<Vec<Attachment>> {
    let mut found = Vec::new();
    for id in ids {
        let entry = cloud.files.find(user_id, *id).await?;
        let blob = entry
            .node
            .blob
            .as_deref()
            .filter(|_| !entry.node.is_dir)
            .ok_or(Error::NotFound)?;
        *total += usize::try_from(entry.node.size).unwrap_or(usize::MAX);
        if *total > MAX_ATTACHMENT_BYTES {
            return Err(Failure::invalid("files", "too_large"));
        }
        let data = tokio::fs::read(cloud.files.blobs().path(blob)?)
            .await
            .map_err(|error| laravel::Error::msg(error.to_string()))?;
        found.push(Attachment {
            name: entry.name.clone(),
            content_type: media_type(Some(&entry.node.mime)),
            data,
        });
    }
    Ok(found)
}

const RASTER: [&str; 4] = ["image/png", "image/jpeg", "image/gif", "image/webp"];

async fn pictures(files: &[UploadedFile]) -> Result<Vec<Attachment>> {
    let mut found = Vec::new();
    for file in files {
        let kind = file.content_type().unwrap_or_default().to_owned();
        if !RASTER.contains(&kind.as_str()) {
            return Err(Failure::invalid("inline", "not_a_picture"));
        }
        let data = file
            .bytes()
            .await
            .map_err(|error| laravel::Error::msg(error.to_string()))?
            .to_vec();
        found.push(Attachment {
            name: file.client_name().to_owned(),
            content_type: kind,
            data,
        });
    }
    Ok(found)
}

async fn carried(
    cloud: &Cloud,
    user_id: i64,
    fields: &MailComposeFields,
    files: &[UploadedFile],
) -> Result<Vec<Attachment>> {
    let mut found = Vec::new();
    let mut total = 0_usize;
    for file in files {
        let data = file
            .bytes()
            .await
            .map_err(|error| laravel::Error::msg(error.to_string()))?
            .to_vec();
        total += data.len();
        found.push(Attachment {
            name: file.client_name().to_owned(),
            content_type: media_type(file.client_content_type()),
            data,
        });
    }
    if let Some(source) = &fields.source {
        let loaded = load(cloud, user_id, source).await?;
        for index in &fields.keep {
            let index = usize::try_from(*index).map_err(|_| Error::NotFound)?;
            let (part, data) = web::attachment(&loaded.raw, index).ok_or(Error::NotFound)?;
            total += data.len();
            found.push(Attachment {
                name: part.name,
                content_type: part.content_type,
                data,
            });
        }
    }
    if total > MAX_ATTACHMENT_BYTES {
        return Err(Failure::invalid("files", "too_large"));
    }
    found.extend(from_files(cloud, user_id, &fields.file_ids, &mut total).await?);
    Ok(found)
}

async fn threading(
    cloud: &Cloud,
    user_id: i64,
    parent: Option<&MailRef>,
) -> Result<(Option<String>, Vec<String>)> {
    let Some(parent) = parent else {
        return Ok((None, Vec::new()));
    };
    let loaded = load(cloud, user_id, parent).await?;
    let mut references = loaded.stored.reference_ids.clone();
    references.extend(loaded.stored.rfc_message_id.clone());
    Ok((loaded.stored.rfc_message_id.clone(), references))
}

async fn outgoing(
    cloud: &Cloud,
    webmail: &WebMail,
    account: &Account,
    fields: &MailComposeFields,
    files: &[UploadedFile],
    inline: &[UploadedFile],
) -> Result<Outgoing> {
    let mut from = web::recipient(&fields.from).map_err(|_| Failure::invalid("from", "address"))?;
    from.name.clone_from(&account.user.display_name);
    let (in_reply_to, references) =
        threading(cloud, account.user.id, fields.reply_to.as_ref()).await?;

    Ok(Outgoing {
        from,
        to: people("to", &fields.to)?,
        cc: people("cc", &fields.cc)?,
        bcc: people("bcc", &fields.bcc)?,
        subject: fields.subject.clone(),
        body: fields.body.clone(),
        message_id: webmail.new_message_id(),
        date: webmail.now(),
        in_reply_to,
        references,
        attachments: carried(cloud, account.user.id, fields, files).await?,
        inline_images: pictures(inline).await?,
    })
}

fn refused(error: SendError) -> Failure {
    match error {
        SendError::NotYours => Failure::invalid("from", "not_yours"),
        SendError::Invalid(code) => Failure::invalid("to", code),
        SendError::Throttled => laravel::abort_with(429, "too many messages, retry later").into(),
        SendError::Failed => laravel::abort_with(503, "the message could not be stored").into(),
    }
}

async fn forget(cloud: &Cloud, user_id: i64, draft: Option<&MailRef>) -> Result<()> {
    if let Some(draft) = draft {
        let outcome = cloud
            .mail
            .remove_messages(user_id, draft.mailbox_id, &[draft.uid])
            .await;
        match outcome {
            Ok(_) | Err(Error::NotFound) => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

async fn answered(cloud: &Cloud, user_id: i64, parent: Option<&MailRef>) {
    if let Some(parent) = parent {
        let op = FlagOp::Add(Flags {
            answered: true,
            ..Flags::default()
        });
        let _ = cloud
            .mail
            .store_flags(user_id, parent.mailbox_id, &[parent.uid], &op, None)
            .await;
    }
}

pub async fn send(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    webmail: Inject<WebMail>,
    Valid(form): Valid<Compose>,
) -> Result<StatusCode> {
    let fields: MailComposeFields = parse_body(form.fields.as_bytes())?;
    let me = account.user.id;
    let message = outgoing(
        &cloud,
        &webmail,
        &account,
        &fields,
        form.files.as_deref().unwrap_or_default(),
        form.inline.as_deref().unwrap_or_default(),
    )
    .await?;
    let report = webmail.send(me, &message).await.map_err(refused)?;
    forget(&cloud, me, fields.draft.as_ref()).await?;
    answered(&cloud, me, fields.reply_to.as_ref()).await;
    if report.failed.is_empty() {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(Failure::invalid("to", "undeliverable"))
    }
}

pub async fn draft(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    webmail: Inject<WebMail>,
    Valid(form): Valid<Compose>,
) -> Result<Json<MailDraftSaved>> {
    let fields: MailComposeFields = parse_body(form.fields.as_bytes())?;
    let me = account.user.id;
    let message = outgoing(
        &cloud,
        &webmail,
        &account,
        &fields,
        form.files.as_deref().unwrap_or_default(),
        form.inline.as_deref().unwrap_or_default(),
    )
    .await?;
    let saved = webmail.save_draft(me, &message).await.map_err(refused)?;
    forget(&cloud, me, fields.draft.as_ref()).await?;

    Ok(Json(MailDraftSaved {
        draft: MailRef {
            mailbox_id: saved.mailbox_id,
            uid: saved.uid,
        },
    }))
}
