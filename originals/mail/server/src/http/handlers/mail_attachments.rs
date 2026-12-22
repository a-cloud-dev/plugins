use acloud_api::{MailRef, MailSavedFile};
use acloud_core::files::{Condition, Put};
use acloud_core::{Cloud, Error};
use acloud_mail::web;
use bytes::Bytes;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;
use crate::support::mail_views::load;
use crate::support::names::numbered;

const FOLDER: &str = "Mail attachments";
const ATTEMPTS: u32 = 50;

async fn folder(cloud: &Cloud, user_id: i64) -> Result<(i64, String)> {
    let root = cloud.files.root(user_id).await?;
    let existing = cloud
        .files
        .children(user_id, root.node.id)
        .await?
        .into_iter()
        .find(|entry| entry.node.is_dir && entry.name == FOLDER);
    let entry = match existing {
        Some(entry) => entry,
        None => {
            cloud
                .files
                .create_dir(user_id, root.node.id, FOLDER)
                .await?
        }
    };

    Ok((entry.node.id, entry.name))
}

pub async fn save(
    Authenticated(account): Authenticated<Account>,
    Params((mailbox_id, uid, index)): Params<(i64, i64, usize)>,
    cloud: Inject<Cloud>,
) -> Result<Response> {
    let me = account.user.id;
    let loaded = load(&cloud, me, &MailRef { mailbox_id, uid }).await?;
    let (part, data) = web::attachment(&loaded.raw, index).ok_or(Error::NotFound)?;
    let (folder_id, folder_name) = folder(&cloud, me).await?;
    let blob = cloud
        .files
        .blobs()
        .store(
            futures_util::stream::iter([Ok::<_, std::io::Error>(Bytes::from(data))]),
            None,
        )
        .await?;
    for attempt in 1..=ATTEMPTS {
        let name = if attempt == 1 {
            part.name.clone()
        } else {
            numbered(&part.name, attempt)
        };
        let put = Put {
            condition: Condition::MustNotExist,
            ..Put::new(folder_id, name.clone(), blob.clone())
        };
        match cloud.files.put(me, put).await {
            Ok(written) => {
                let saved = MailSavedFile {
                    id: written.entry.node.id,
                    folder_id,
                    name,
                    folder_name,
                };
                return Ok((StatusCode::CREATED, Json(saved)).into_response());
            }
            Err(Error::AlreadyExists(_) | Error::Changed) => {}
            Err(other) => return Err(other.into()),
        }
    }

    Err(Error::AlreadyExists(part.name).into())
}
