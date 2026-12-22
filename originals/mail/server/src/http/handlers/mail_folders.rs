use acloud_api::MailboxView;
use acloud_core::{Cloud, Error};
use laravel::prelude::*;

use crate::http::{Failure, Result};
use crate::support::Account;
use crate::support::mail_views;

#[laravel::input]
#[validate(authenticated)]
pub struct FolderInput {
    #[validate(required, max_length(512))]
    name: String,
}

async fn view(cloud: &Cloud, user_id: i64, id: i64) -> Result<MailboxView> {
    let mailbox = cloud.mail.mailbox(user_id, id).await?;
    let status = cloud.mail.mailbox_status(user_id, id).await?;

    Ok(mail_views::mailbox(&mailbox, &status))
}

fn refused(error: Error) -> Failure {
    match error {
        Error::AlreadyExists(_) => Failure::invalid("name", "already_exists"),
        other => Failure::on_field(other, "name"),
    }
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<FolderInput>,
) -> Result<Response> {
    let me = account.user.id;
    let created = cloud
        .mail
        .create_mailbox(me, input.name.trim())
        .await
        .map_err(refused)?;

    Ok((
        StatusCode::CREATED,
        Json(view(&cloud, me, created.id).await?),
    )
        .into_response())
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<FolderInput>,
) -> Result<Json<MailboxView>> {
    let me = account.user.id;
    let current = cloud.mail.mailbox(me, id).await?;
    if current.role.is_some() {
        return Err(Failure::invalid("name", "special_mailbox"));
    }
    cloud
        .mail
        .rename_mailbox(me, id, input.name.trim())
        .await
        .map_err(refused)?;

    Ok(Json(view(&cloud, me, id).await?))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<i64>,
    cloud: Inject<Cloud>,
) -> Result<StatusCode> {
    let me = account.user.id;
    let status = cloud.mail.mailbox_status(me, id).await?;
    if status.exists > 0 {
        return Err(Failure::invalid("name", "not_empty"));
    }
    cloud.mail.delete_mailbox(me, id).await.map_err(refused)?;

    Ok(StatusCode::NO_CONTENT)
}
