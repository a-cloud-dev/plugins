use acloud_matrix::Matrix;
use laravel::prelude::*;

use crate::http::Result;
use crate::support::Account;

pub async fn show(
    Authenticated(account): Authenticated<Account>,
    Params(position): Params<i64>,
    matrix: Inject<Matrix>,
) -> Result<Redirect> {
    let event = matrix
        .cloud
        .chat
        .event_at_pos(account.user.id, position)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let room =
        percent_encoding::utf8_percent_encode(&event.room_id, percent_encoding::NON_ALPHANUMERIC);
    let target =
        percent_encoding::utf8_percent_encode(&event.event_id, percent_encoding::NON_ALPHANUMERIC);

    Ok(Redirect::to(format!("/chat/{room}?around={target}")))
}
