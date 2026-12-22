use acloud_api::ChatCallJoin;
use acloud_core::chat::View;
use acloud_core::secret::{random_token, unix_now};
use acloud_dav::ClientAddress;
use acloud_matrix::Matrix;
use axum::Extension;
use laravel::config::Section;
use laravel::prelude::*;

use crate::config::CallsConfig;
use crate::http::Result;
use crate::http::handlers::file_content::client_of;
use crate::support::Account;
use crate::support::call_tokens::{self, Participant};
use crate::support::chat::fail;

const DEVICE_SUFFIX: usize = 6;

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    matrix: Inject<Matrix>,
    config: Section<CallsConfig>,
    address: Option<Extension<ClientAddress>>,
) -> Result<Json<ChatCallJoin>> {
    let livekit = config.livekit().ok_or_else(|| laravel::abort(404))?;
    if matrix.cloud.chat.view(&room, account.user.id).await? != View::Joined {
        return Err(laravel::abort(403).into());
    }
    let mut actor = matrix
        .web_session(account.user.id, &client_of(address))
        .await
        .map_err(|error| fail(&error))?;
    actor.device_id = format!("WEB{}", random_token(DEVICE_SUFFIX).to_uppercase());
    let identity = format!("{}:{}", actor.mxid, actor.device_id);
    let name = call_tokens::matrix_room_name(&room);
    let participant = Participant {
        identity: &identity,
        name: &account.user.display_name,
        room: &name,
        can_chat: true,
    };
    let minted = call_tokens::mint(&livekit, &participant, unix_now())
        .map_err(|error| laravel::Error::new(500, error))?;
    if let Err(error) = matrix.web_call_member(&actor, &room, &name, true).await {
        tracing::warn!(
            status = error.status().as_u16(),
            "the call membership could not be announced"
        );
    }
    matrix
        .audit_session(
            &actor,
            "chat.call.token",
            "chat_room",
            &room,
            &[("client", "web")],
        )
        .await;

    Ok(Json(ChatCallJoin {
        url: livekit.url.to_owned(),
        token: minted.token,
        identity,
        room: name,
    }))
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
    headers: axum::http::HeaderMap,
) -> Result<StatusCode> {
    let device = headers
        .get("x-chat-device")
        .and_then(|value| value.to_str().ok())
        .filter(|value| value.starts_with("WEB"))
        .map(str::to_owned);
    let Some(device) = device else {
        return Ok(StatusCode::NO_CONTENT);
    };
    let mut actor = matrix
        .web_session(account.user.id, &client_of(address))
        .await
        .map_err(|error| fail(&error))?;
    actor.device_id = device;
    let name = call_tokens::matrix_room_name(&room);
    let _ = matrix.web_call_member(&actor, &room, &name, false).await;

    Ok(StatusCode::NO_CONTENT)
}
