use acloud_core::Cloud;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::http::Result;
use crate::support::Account;
use crate::support::meet_policy::RoomPolicy;

#[laravel::input]
#[validate(authenticated)]
pub struct Decision {
    admit: bool,
}

pub async fn update(
    Authenticated(account): Authenticated<Account>,
    Params((code, id)): Params<(String, i64)>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<Decision>,
) -> Result<Redirect> {
    let room = cloud.calls.room(&code).await?;
    account.authorize(RoomPolicy::host, &room).await?;
    cloud
        .calls
        .decide(account.user.id, room.id, id, input.admit)
        .await?;

    Ok(Redirect::back())
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChatSwitch {
    chat: bool,
}

pub async fn chat(
    Authenticated(account): Authenticated<Account>,
    Params(code): Params<String>,
    cloud: Inject<Cloud>,
    Valid(input): Valid<ChatSwitch>,
) -> Result<Redirect> {
    let room = cloud.calls.room(&code).await?;
    account.authorize(RoomPolicy::host, &room).await?;
    cloud
        .calls
        .set_chat(account.user.id, &code, input.chat)
        .await?;

    Ok(Redirect::back())
}
