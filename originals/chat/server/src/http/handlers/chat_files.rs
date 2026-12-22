use acloud_api::FileEntry;
use acloud_core::access::{TargetKind, decide};
use acloud_core::chat::{Membership, View};
use acloud_core::files::{Condition, Put};
use acloud_core::shares::{NewGrantee, PasswordChange, ShareTerms};
use acloud_core::{Cloud, Error, StoredBlob};
use acloud_dav::ClientAddress;
use acloud_matrix::Matrix;
use axum::Extension;
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::json;

use crate::http::handlers::file_content::client_of;
use crate::http::handlers::file_shares::{RoleName, permissions};
use crate::http::middleware::zone::{self, ResolvedZone};
use crate::http::{Failure, Result};
use crate::support::chat::fail;
use crate::support::{Account, views};

const SAVE_ATTEMPTS: u32 = 50;
const TXN_LENGTH: usize = 16;

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct Sharing {
    #[validate(min_value(1).message("min_value::min"))]
    file_id: i64,
    #[validate(required.message("required"))]
    role: RoleName,
}

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct Saving {
    #[validate(min_value(1).message("min_value::min"))]
    folder_id: i64,
}

fn files_gate(resolved: &Option<Extension<ResolvedZone>>) -> Option<Response> {
    let Extension(zone_ctx) = resolved.as_ref()?;
    let decision = decide(
        &zone_ctx.snapshot,
        &zone_ctx.trust,
        TargetKind::App,
        "files",
    );
    let (required_zone, zone_label, _) = decision.restriction()?;
    Some(zone::zone_restricted_response(
        "files",
        required_zone.to_owned(),
        zone_label.to_owned(),
    ))
}

pub async fn share(
    Authenticated(account): Authenticated<Account>,
    Params(room): Params<String>,
    matrix: Inject<Matrix>,
    cloud: Inject<Cloud>,
    address: Option<Extension<ClientAddress>>,
    resolved: Option<Extension<ResolvedZone>>,
    Valid(input): Valid<Sharing>,
) -> Result<Response> {
    if let Some(blocked) = files_gate(&resolved) {
        return Ok(blocked);
    }
    if cloud.chat.view(&room, account.user.id).await? != View::Joined {
        return Err(laravel::abort(404).into());
    }
    if cloud
        .chat
        .state_event_for(&room, account.user.id, "m.room.encryption", "")
        .await?
        .is_some()
    {
        return Err(laravel::abort(403).into());
    }
    let entry = cloud.files.find(account.user.id, input.file_id).await?;
    grant_room_members(&cloud, &room, account.user.id, input.file_id, input.role).await?;
    let role = if matches!(input.role, RoleName::Editor) {
        "editor"
    } else {
        "viewer"
    };
    let content = json!({
        "msgtype": "m.text",
        "body": entry.name,
        "org.acloud.file": { "id": input.file_id, "name": entry.name, "role": role },
    });
    let actor = matrix
        .web_session(account.user.id, &client_of(address))
        .await
        .map_err(|error| fail(&error))?;
    let txn = acloud_core::secret::random_token(TXN_LENGTH);
    matrix
        .web_send(&actor, &room, &txn, content)
        .await
        .map_err(|error| fail(&error))?;

    Ok(Redirect::back().into_response())
}

async fn grant_room_members(
    cloud: &Cloud,
    room: &str,
    owner: i64,
    file_id: i64,
    role: RoleName,
) -> Result<()> {
    let members = cloud.chat.member_user_ids(room, Membership::Join).await?;
    for member in members.into_iter().filter(|member| *member != owner) {
        let terms = ShareTerms {
            permissions: permissions(role),
            expires_at: None,
            password: PasswordChange::Keep,
        };
        match cloud
            .shares
            .create(owner, file_id, NewGrantee::User(member), terms)
            .await
        {
            Ok(created) => {
                cloud
                    .chat
                    .record_file_share(room, member, owner, created.id)
                    .await?;
            }
            Err(Error::AlreadyExists(_)) => {}
            Err(error) => return Err(error.into()),
        }
    }
    Ok(())
}

pub async fn save(
    Authenticated(account): Authenticated<Account>,
    Params(id): Params<String>,
    cloud: Inject<Cloud>,
    resolved: Option<Extension<ResolvedZone>>,
    Valid(input): Valid<Saving>,
) -> Result<Response> {
    if let Some(blocked) = files_gate(&resolved) {
        return Ok(blocked);
    }
    if !cloud.chat.media_visible_to(account.user.id, &id).await? {
        return Err(laravel::abort(404).into());
    }
    let media = cloud.chat.media(&id).await?;
    let name = media.filename.clone().unwrap_or_else(|| "file".to_owned());
    for attempt in 0..=SAVE_ATTEMPTS {
        let candidate = if attempt == 0 {
            name.clone()
        } else {
            crate::support::names::numbered(&name, attempt)
        };
        let blob = StoredBlob {
            hash: media.blob.clone(),
            size: media.size,
        };
        let put = Put {
            condition: Condition::MustNotExist,
            ..Put::new(input.folder_id, candidate, blob)
        };
        match cloud.files.put(account.user.id, put).await {
            Ok(written) => {
                let entry: FileEntry = views::file_entry(&written.entry);
                return Ok(Json(entry).into_response());
            }
            Err(Error::AlreadyExists(_) | Error::Changed) => {}
            Err(error) => return Err(Failure::from(error)),
        }
    }

    Err(laravel::abort_with(409, "already_exists").into())
}
