use acloud_api::RoomView;
use acloud_core::Cloud;
use acloud_core::calls::{NewRoom, Room, parse_code};
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::http::{Failure, Result};
use crate::support::{Account, meet};

#[laravel::input]
#[validate(authenticated)]
#[serde(rename_all = "camelCase")]
pub struct NewMeeting {
    #[serde(default)]
    #[validate(max_length(120).message("max_length::max"))]
    title: Option<String>,
    #[serde(default = "lobby_by_default")]
    lobby: bool,
    #[serde(default)]
    event_uid: Option<String>,
}

const fn lobby_by_default() -> bool {
    true
}

#[laravel::input]
#[validate(authenticated)]
pub struct JoinCode {
    #[validate(required.message("required"))]
    code: String,
}

async fn create(cloud: &Cloud, account: &Account, input: NewMeeting) -> Result<Room> {
    let new = NewRoom {
        title: input.title.unwrap_or_default(),
        event_uid: input.event_uid,
        lobby: input.lobby,
    };

    Ok(cloud.calls.create_room(account.user.id, new).await?)
}

pub async fn store(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<NewMeeting>,
) -> Result<Redirect> {
    let room = create(&cloud, &account, input).await?;

    Ok(Redirect::to(format!("/meet/{}", room.code)))
}

pub async fn api(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<NewMeeting>,
) -> Result<Response> {
    let room = create(&cloud, &account, input).await?;
    let view: RoomView = meet::room_view(&room, Some(account.user.id));

    Ok((StatusCode::CREATED, Json(view)).into_response())
}

pub async fn join(
    Authenticated(_account): Authenticated<Account>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<JoinCode>,
) -> Result<Redirect> {
    let Some(code) = parse_code(&input.code) else {
        return Err(Failure::invalid("code", "code_invalid"));
    };
    match cloud.calls.room(&code).await {
        Ok(room) => Ok(Redirect::to(format!("/meet/{}", room.code))),
        Err(acloud_core::Error::NotFound) => Err(Failure::invalid("code", "code_unknown")),
        Err(error) => Err(error.into()),
    }
}
