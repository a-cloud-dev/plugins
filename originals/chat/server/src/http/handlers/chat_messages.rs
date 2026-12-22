use acloud_api::SendChatMessage;
use acloud_core::chat::RelationQuery;
use acloud_core::secret::random_token;
use acloud_matrix::{Matrix, WebSession};
use axum::Extension;
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::http::Result;
use crate::http::handlers::file_content::client_of;
use crate::support::Account;
use crate::support::chat::fail;
use acloud_dav::ClientAddress;

const MAX_BODY: usize = 16 * 1024;

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct Outgoing {
    #[validate(max_length(16384).message("max_length::max"))]
    body: Option<String>,
    reply_to: Option<String>,
    thread_root: Option<String>,
    mentions: Option<Vec<String>>,
    media_id: Option<String>,
    txn: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Edit {
    #[validate(required.message("required"), max_length(16384).message("max_length::max"))]
    body: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Reaction {
    #[validate(required.message("required"), max_length(32).message("max_length::max"))]
    key: String,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct Marker {
    #[validate(required.message("required"))]
    event_id: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Typing {
    typing: bool,
}

impl From<Outgoing> for SendChatMessage {
    fn from(input: Outgoing) -> Self {
        Self {
            body: input.body.unwrap_or_default(),
            reply_to: input.reply_to,
            thread_root: input.thread_root,
            mentions: input.mentions.unwrap_or_default(),
            media_id: input.media_id,
            txn: input.txn,
        }
    }
}
const MAX_MENTIONS: usize = 50;
const TXN_LENGTH: usize = 16;

async fn session(
    matrix: &Matrix,
    account: &Account,
    address: Option<Extension<ClientAddress>>,
) -> Result<WebSession> {
    matrix
        .web_session(account.user.id, &client_of(address))
        .await
        .map_err(|error| fail(&error))
}

fn invalid(field: &str) -> crate::http::Failure {
    crate::http::Failure::invalid(field, "invalid")
}

fn relation(input: &SendChatMessage) -> Option<Value> {
    match (&input.thread_root, &input.reply_to) {
        (Some(root), reply) => Some(json!({
            "rel_type": "m.thread",
            "event_id": root,
            "is_falling_back": reply.is_none(),
            "m.in_reply_to": { "event_id": reply.as_deref().unwrap_or(root) },
        })),
        (None, Some(reply)) => Some(json!({ "m.in_reply_to": { "event_id": reply } })),
        (None, None) => None,
    }
}

async fn media_content(matrix: &Matrix, user_id: i64, media_id: &str) -> Result<Value> {
    let media = matrix.cloud.chat.media(media_id).await?;
    if media.owner_id != Some(user_id) {
        return Err(laravel::abort(403).into());
    }
    let server = matrix.server_name().await.map_err(|error| fail(&error))?;
    let msgtype = match media.content_type.split('/').next() {
        Some("image") if acloud_matrix::is_image(&media.content_type) => "m.image",
        Some("audio") => "m.audio",
        Some("video") => "m.video",
        _ => "m.file",
    };
    Ok(json!({
        "msgtype": msgtype,
        "body": media.filename.clone().unwrap_or_else(|| "file".to_owned()),
        "url": acloud_matrix::mxc(&server, &media.media_id),
        "info": { "mimetype": media.content_type, "size": media.size },
    }))
}

async fn content_of(matrix: &Matrix, user_id: i64, input: &SendChatMessage) -> Result<Value> {
    if input.body.len() > MAX_BODY || input.mentions.len() > MAX_MENTIONS {
        return Err(invalid("body"));
    }
    let mut content = match &input.media_id {
        Some(id) => media_content(matrix, user_id, id).await?,
        None if input.body.trim().is_empty() => return Err(invalid("body")),
        None => json!({ "msgtype": "m.text", "body": input.body }),
    };
    if let Some(found) = relation(input) {
        content["m.relates_to"] = found;
    }
    if !input.mentions.is_empty() {
        content["m.mentions"] = json!({ "user_ids": input.mentions });
    }
    Ok(content)
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
    Valid(input): Valid<Outgoing>,
) -> Result<Redirect> {
    let input = SendChatMessage::from(input);
    let content = content_of(&matrix, account.user.id, &input).await?;
    let actor = session(&matrix, &account, address).await?;
    let txn = input
        .txn
        .clone()
        .unwrap_or_else(|| random_token(TXN_LENGTH));
    matrix
        .web_send(&actor, &room, &txn, content)
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::back())
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params((room, event)): Params<(String, String)>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
    Valid(input): Valid<Edit>,
) -> Result<Redirect> {
    if input.body.trim().is_empty() || input.body.len() > MAX_BODY {
        return Err(invalid("body"));
    }
    let actor = session(&matrix, &account, address).await?;
    let target = matrix
        .cloud
        .chat
        .event(&room, account.user.id, &event)
        .await?;
    if target.sender != actor.mxid || target.event_type != "m.room.message" {
        return Err(laravel::abort(403).into());
    }
    let content = json!({
        "msgtype": "m.text",
        "body": format!("* {}", input.body),
        "m.new_content": { "msgtype": "m.text", "body": input.body },
        "m.relates_to": { "rel_type": "m.replace", "event_id": event },
    });
    matrix
        .web_send(&actor, &room, &random_token(TXN_LENGTH), content)
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::back())
}

pub async fn destroy(
    Authenticated(account): Authenticated<Account>,
    Params((room, event)): Params<(String, String)>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
) -> Result<Redirect> {
    let actor = session(&matrix, &account, address).await?;
    matrix
        .web_redact(&actor, &room, &event, &random_token(TXN_LENGTH))
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::back())
}

pub async fn react(
    Authenticated(account): Authenticated<Account>,
    Params((room, event)): Params<(String, String)>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
    Valid(input): Valid<Reaction>,
) -> Result<Redirect> {
    if input.key.is_empty() || input.key.chars().count() > 16 {
        return Err(invalid("key"));
    }
    let actor = session(&matrix, &account, address).await?;
    let existing = matrix
        .cloud
        .chat
        .relations(&RelationQuery {
            room_id: room.clone(),
            user_id: account.user.id,
            target: event.clone(),
            rel_type: Some("m.annotation".to_owned()),
            event_type: Some("m.reaction".to_owned()),
            backward: false,
            from: None,
            to: None,
            limit: 100,
            recurse: false,
        })
        .await?
        .events
        .into_iter()
        .find(|found| {
            found.sender == actor.mxid
                && found.redacted_by.is_none()
                && found.content["m.relates_to"]["key"].as_str() == Some(&input.key)
        });
    let txn = random_token(TXN_LENGTH);
    match existing {
        Some(found) => {
            matrix
                .web_redact(&actor, &room, &found.event_id, &txn)
                .await
        }
        None => {
            let content = json!({
                "m.relates_to": { "rel_type": "m.annotation", "event_id": event, "key": input.key },
            });
            matrix.web_react(&actor, &room, &txn, content).await
        }
    }
    .map_err(|error| fail(&error))?;

    Ok(Redirect::back())
}

pub async fn read(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
    Valid(input): Valid<Marker>,
) -> Result<Redirect> {
    let actor = session(&matrix, &account, address).await?;
    matrix
        .cloud
        .chat
        .event(&room, account.user.id, &input.event_id)
        .await?;
    matrix
        .web_read(&actor, &room, &input.event_id)
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::back())
}

pub async fn typing(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    matrix: Inject<Matrix>,
    address: Option<Extension<ClientAddress>>,
    Valid(input): Valid<Typing>,
) -> Result<StatusCode> {
    let actor = session(&matrix, &account, address).await?;
    matrix
        .web_typing(&actor, &room, input.typing)
        .await
        .map_err(|error| fail(&error))?;

    Ok(StatusCode::NO_CONTENT)
}
