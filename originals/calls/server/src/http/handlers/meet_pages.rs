use acloud_api::MeetHome;
use acloud_core::Cloud;
use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::Result;
use crate::support::{Account, meet};

pub async fn index(
    Authenticated(account): Authenticated<Account>,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let viewer = Some(account.user.id);
    let rooms = cloud
        .calls
        .rooms_of(account.user.id)
        .await?
        .iter()
        .map(|room| meet::room_view(room, viewer))
        .collect();
    let meet = MeetHome { rooms };

    Ok(inertia::render("meet/Landing", props! { meet }))
}

pub async fn show(
    Params(code): Params<String>,
    auth: Auth<Account>,
    session: Session,
    cloud: Inject<Cloud>,
) -> Result<Page> {
    let room = cloud.calls.room(&code).await?;
    let account = auth.user().await?;
    let viewer = account.as_ref().map(|account| account.user.id);
    let standing = meet::standing(&cloud, &session, &room, account.as_ref()).await?;
    let access = meet::access(&cloud, &room, standing, viewer).await?;
    let room = meet::room_view(&room, viewer);

    Ok(inertia::render("meet/Room", props! { room, access }))
}
