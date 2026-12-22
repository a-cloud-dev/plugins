use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use serde::{Deserialize, Serialize};

use crate::config::LiveKit;

pub const TOKEN_SECONDS: i64 = 10 * 60;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct VideoGrant {
    pub room_join: bool,
    pub room: String,
    pub can_publish: bool,
    pub can_subscribe: bool,
    pub can_publish_data: bool,
    pub can_update_own_metadata: bool,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Claims {
    pub iss: String,
    pub sub: String,
    pub name: String,
    pub nbf: i64,
    pub iat: i64,
    pub exp: i64,
    pub video: VideoGrant,
}

pub struct Participant<'a> {
    pub identity: &'a str,
    pub name: &'a str,
    pub room: &'a str,
    pub can_chat: bool,
}

pub struct Minted {
    pub token: String,
    pub expires_at: i64,
}

pub fn mint(
    livekit: &LiveKit<'_>,
    participant: &Participant<'_>,
    now: i64,
) -> Result<Minted, jsonwebtoken::errors::Error> {
    let expires_at = now + TOKEN_SECONDS;
    let claims = Claims {
        iss: livekit.api_key.to_owned(),
        sub: participant.identity.to_owned(),
        name: participant.name.to_owned(),
        nbf: now,
        iat: now,
        exp: expires_at,
        video: VideoGrant {
            room_join: true,
            room: participant.room.to_owned(),
            can_publish: true,
            can_subscribe: true,
            can_publish_data: participant.can_chat,
            can_update_own_metadata: true,
        },
    };
    let token = encode(
        &Header::new(Algorithm::HS256),
        &claims,
        &EncodingKey::from_secret(livekit.api_secret.as_bytes())?,
    )?;
    Ok(Minted { token, expires_at })
}

pub fn matrix_room_name(room_id: &str) -> String {
    use base64::Engine;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use sha2::{Digest, Sha256};

    format!(
        "matrix-{}",
        URL_SAFE_NO_PAD.encode(Sha256::digest(room_id.as_bytes()))
    )
}
