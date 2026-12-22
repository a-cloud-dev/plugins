use acloud_core::Cloud;
use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::validation::Valid;

use crate::http::Result;
use crate::support::{Account, meet};

#[laravel::input]
#[validate(anyone)]
pub struct GuestName {
    #[validate(required.message("required"), max_length(60).message("max_length::max"))]
    name: String,
}

pub async fn store(
    Params(code): Params<String>,
    auth: Auth<Account>,
    session: Session,
    cloud: Inject<Cloud>,
    Valid(input): Valid<GuestName>,
) -> Result<Redirect> {
    let room = cloud.calls.room(&code).await?;
    if auth.user().await?.is_none() {
        let admission = cloud.calls.request_admission(&room, &input.name).await?;
        meet::remember_guest(&session, &room, &admission);
    }

    Ok(Redirect::to(format!("/meet/{}", room.code)))
}
