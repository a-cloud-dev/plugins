use acloud_api::CallToken;
use acloud_core::Cloud;
use acloud_core::calls::AdmissionStatus;
use acloud_core::secret::unix_now;
use laravel::auth::Auth;
use laravel::config::Section;
use laravel::prelude::*;

use crate::config::CallsConfig;
use crate::http::Result;
use crate::support::Account;
use crate::support::call_tokens::{self, Participant};
use crate::support::meet::{self, Standing};

pub async fn store(
    Params(code): Params<String>,
    auth: Auth<Account>,
    session: Session,
    cloud: Inject<Cloud>,
    config: Section<CallsConfig>,
) -> Result<Json<CallToken>> {
    let livekit = config.livekit().ok_or_else(|| laravel::abort(404))?;
    let room = cloud.calls.room(&code).await?;
    let account = auth.user().await?;
    let (identity, name) = match meet::standing(&cloud, &session, &room, account.as_ref()).await? {
        Standing::Member { identity, name } => (identity, name),
        Standing::Guest(Some(admission)) if admission.status == AdmissionStatus::Admitted => {
            (meet::guest_identity(&admission), admission.name)
        }
        Standing::Guest(_) => return Err(laravel::abort(403).into()),
    };
    let participant = Participant {
        identity: &identity,
        name: &name,
        room: &room.code,
        can_chat: room.chat || room.owner_id.to_string() == identity,
    };
    let minted = call_tokens::mint(&livekit, &participant, unix_now())
        .map_err(|error| laravel::Error::new(500, error))?;

    Ok(Json(CallToken {
        token: minted.token,
        url: livekit.url.to_owned(),
        identity,
        name,
        expires_at: minted.expires_at,
    }))
}
