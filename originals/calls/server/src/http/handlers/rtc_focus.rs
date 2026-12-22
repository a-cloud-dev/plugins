use acloud_core::Cloud;
use acloud_core::chat::View;
use acloud_core::identity::{NewAuditEvent, Outcome};
use acloud_core::secret::unix_now;
use laravel::config::Section;
use laravel::prelude::*;
use serde_json::json;

use crate::config::CallsConfig;
use crate::http::Result;
use crate::support::call_tokens::{self, Participant};

#[laravel::input]
pub struct OpenIdToken {
    #[validate(required)]
    access_token: String,
}

#[laravel::input]
pub struct FocusRequest {
    #[validate(required)]
    room: String,
    #[validate(required)]
    device_id: String,
    #[validate(required)]
    openid_token: OpenIdToken,
}

fn denied() -> laravel::Error {
    laravel::abort(403)
}

pub async fn store(
    cloud: Inject<Cloud>,
    config: Section<CallsConfig>,
    request: Request,
) -> Result<Json<serde_json::Value>> {
    let livekit = config.livekit().ok_or_else(|| laravel::abort(404))?;
    let input: FocusRequest = request.parse()?;
    let user_id = cloud
        .chat
        .openid_user(&input.openid_token.access_token)
        .await
        .map_err(|_| denied())?;
    if cloud.chat.view(&input.room, user_id).await? != View::Joined {
        return Err(denied().into());
    }
    let user = cloud.users.find(user_id).await?;
    let server = cloud.chat.server_name().await?.ok_or_else(denied)?;
    let identity = format!(
        "@{}:{}:{}",
        user.username.to_lowercase(),
        server.server_name,
        input.device_id
    );
    let room = call_tokens::matrix_room_name(&input.room);
    let participant = Participant {
        identity: &identity,
        name: &user.display_name,
        room: &room,
        can_chat: true,
    };
    let minted = call_tokens::mint(&livekit, &participant, unix_now())
        .map_err(|error| laravel::Error::new(500, error))?;
    let event = NewAuditEvent {
        actor_id: Some(user.id),
        actor_name: user.username.clone(),
        action: "chat.call.token".to_owned(),
        outcome: Outcome::Ok,
        object_type: "chat_room".to_owned(),
        object_id: input.room.clone(),
        object_label: input.room.clone(),
        ip: request.ip().to_string(),
        user_agent: "matrix".to_owned(),
        details: std::collections::BTreeMap::new(),
    };
    if let Err(error) = cloud.identity.audit.record(event).await {
        tracing::error!(%error, "the audit log could not be written");
    }

    Ok(Json(json!({ "url": livekit.url, "jwt": minted.token })))
}
