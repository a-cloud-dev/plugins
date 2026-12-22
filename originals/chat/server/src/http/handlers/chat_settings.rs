use acloud_dav::ClientAddress;
use acloud_matrix::{Matrix, WebSession, level_of};
use axum::Extension;
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::http::handlers::file_content::client_of;
use crate::http::{Failure, Result};
use crate::support::Account;
use crate::support::chat::fail;

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[validate(max_length(120).message("max_length::max"))]
    name: Option<String>,
    #[validate(max_length(500).message("max_length::max"))]
    topic: Option<String>,
    avatar_id: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Role {
    #[validate(required.message("required"))]
    role: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Mode {
    #[validate(required.message("required"))]
    mode: String,
}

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

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
    Valid(input): Valid<Settings>,
) -> Result<Redirect> {
    let session = actor(&matrix, &account, address).await?;
    let mut changes: Vec<(&str, Value)> = Vec::new();
    if let Some(name) = input.name.filter(|name| !name.trim().is_empty()) {
        changes.push(("m.room.name", json!({ "name": name.trim() })));
    }
    if let Some(topic) = input.topic {
        changes.push(("m.room.topic", json!({ "topic": topic.trim() })));
    }
    if let Some(id) = input.avatar_id {
        let media = matrix.cloud.chat.media(&id).await?;
        if media.owner_id != Some(account.user.id) || !acloud_matrix::is_image(&media.content_type)
        {
            return Err(laravel::abort(403).into());
        }
        let server = matrix.server_name().await.map_err(|error| fail(&error))?;
        changes.push((
            "m.room.avatar",
            json!({ "url": acloud_matrix::mxc(&server, &id) }),
        ));
    }
    for (kind, content) in changes {
        matrix
            .web_state(&session, &room, kind, content)
            .await
            .map_err(|error| fail(&error))?;
    }

    Ok(Redirect::back())
}

pub async fn role(
    Authenticated(account): Authenticated<Account>,
    Params((room, username)): Params<(String, String)>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
    Valid(input): Valid<Role>,
) -> Result<Redirect> {
    let level = level_of(&input.role).ok_or_else(|| Failure::invalid("role", "invalid"))?;
    let session = actor(&matrix, &account, address).await?;
    let mxid = mxid_of(&matrix, &username).await?;
    matrix
        .web_role(&session, &room, &mxid, level)
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::back())
}

async fn moderate(
    account: &Account,
    matrix: &Matrix,
    address: Option<Extension<ClientAddress>>,
    (room, username): (String, String),
    action: &str,
) -> Result<Redirect> {
    let session = actor(matrix, account, address).await?;
    let mxid = mxid_of(matrix, &username).await?;
    matrix
        .web_moderate(&session, &room, &mxid, action)
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::back())
}

pub async fn kick(
    Authenticated(account): Authenticated<Account>,
    Params(target): Params<(String, String)>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
) -> Result<Redirect> {
    moderate(&account, &matrix, address, target, "kick").await
}

pub async fn ban(
    Authenticated(account): Authenticated<Account>,
    Params(target): Params<(String, String)>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
) -> Result<Redirect> {
    moderate(&account, &matrix, address, target, "ban").await
}

pub async fn unban(
    Authenticated(account): Authenticated<Account>,
    Params(target): Params<(String, String)>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
) -> Result<Redirect> {
    moderate(&account, &matrix, address, target, "unban").await
}

pub async fn notifications(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
    Valid(input): Valid<Mode>,
) -> Result<Redirect> {
    let session = actor(&matrix, &account, address).await?;
    if matrix.cloud.chat.view(&room, account.user.id).await? != acloud_core::chat::View::Joined {
        return Err(laravel::abort(404).into());
    }
    matrix
        .web_notification_mode(&session, &room, &input.mode)
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::back())
}
