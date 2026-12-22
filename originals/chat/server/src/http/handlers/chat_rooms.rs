use acloud_api::CreateChatRoom;
use acloud_core::chat::Membership;
use acloud_dav::ClientAddress;
use acloud_matrix::{Matrix, NewChat, WebSession};
use axum::Extension;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::http::handlers::file_content::client_of;
use crate::http::{Failure, Result};
use crate::support::Account;
use crate::support::chat::fail;

#[laravel::input]
#[validate(authenticated)]
pub struct Creation {
    #[validate(max_length(120).message("max_length::max"))]
    name: Option<String>,
    #[validate(max_length(500).message("max_length::max"))]
    topic: Option<String>,
    members: Option<Vec<String>>,
    direct: Option<bool>,
    encrypted: Option<bool>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Invitation {
    #[validate(required.message("required"))]
    username: String,
}

const MAX_NAME: usize = 120;
const MAX_TOPIC: usize = 500;
const MAX_MEMBERS: usize = 200;

async fn actor(
    matrix: &Matrix,
    account: &Account,
    address: Option<Extension<ClientAddress>>,
) -> Result<WebSession> {
    matrix
        .web_session(account.user.id, &client_of(address))
        .await
        .map_err(|error| fail(&error))
}

async fn mxid_of(matrix: &Matrix, username: &str) -> Result<String> {
    let server = matrix.server_name().await.map_err(|error| fail(&error))?;
    Ok(format!("@{}:{server}", username.trim().to_lowercase()))
}

async fn existing_direct(
    matrix: &Matrix,
    user_id: i64,
    peer: &str,
    encrypted: bool,
) -> Result<Option<String>> {
    let chat = &matrix.cloud.chat;
    for item in chat
        .rooms_of_user(user_id, Some(Membership::Join), 200, 0)
        .await?
    {
        if item.kind != "dm" {
            continue;
        }
        let members = chat.members(&item.room_id, user_id, None).await?;
        let found = members.iter().any(|member| {
            member.state_key.as_deref() == Some(peer)
                && matches!(
                    member.content["membership"].as_str(),
                    Some("join" | "invite")
                )
        });
        if found
            && chat
                .state_event_for(&item.room_id, user_id, "m.room.encryption", "")
                .await?
                .is_some()
                == encrypted
        {
            return Ok(Some(item.room_id));
        }
    }
    Ok(None)
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
    Valid(input): Valid<Creation>,
) -> Result<Redirect> {
    let input = CreateChatRoom {
        name: input.name.unwrap_or_default(),
        topic: input.topic.unwrap_or_default(),
        members: input.members.unwrap_or_default(),
        direct: input.direct.unwrap_or(false),
        encrypted: input.encrypted.unwrap_or(false) || matrix.requires_chat_encryption().await,
    };
    if input.members.len() > MAX_MEMBERS
        || input.name.chars().count() > MAX_NAME
        || input.topic.chars().count() > MAX_TOPIC
        || (input.direct && input.members.len() != 1)
        || (!input.direct && input.name.trim().is_empty())
    {
        return Err(Failure::invalid("name", "invalid"));
    }
    let session = actor(&matrix, &account, address).await?;
    let mut invite = Vec::new();
    for username in &input.members {
        invite.push(mxid_of(&matrix, username).await?);
    }
    if input.direct
        && let Some(room) =
            existing_direct(&matrix, account.user.id, &invite[0], input.encrypted).await?
    {
        return Ok(Redirect::to(format!("/chat/{room}")));
    }
    let room = matrix
        .web_create(
            &session,
            NewChat {
                name: input.name.trim().to_owned(),
                topic: input.topic.trim().to_owned(),
                invite,
                direct: input.direct,
                encrypted: input.encrypted,
            },
        )
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::to(format!("/chat/{room}")))
}

pub async fn invite(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
    Valid(input): Valid<Invitation>,
) -> Result<Redirect> {
    let session = actor(&matrix, &account, address).await?;
    let mxid = mxid_of(&matrix, &input.username).await?;
    matrix
        .web_invite(&session, &room, &mxid)
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::back())
}

pub async fn join(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
) -> Result<Redirect> {
    let session = actor(&matrix, &account, address).await?;
    matrix
        .web_join(&session, &room)
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::to(format!("/chat/{room}")))
}

pub async fn leave(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
) -> Result<Redirect> {
    let session = actor(&matrix, &account, address).await?;
    matrix
        .web_leave(&session, &room)
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::to("/chat"))
}
